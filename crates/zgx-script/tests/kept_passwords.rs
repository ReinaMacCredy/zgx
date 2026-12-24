//! `ScriptHost::keep_passwords`: a password field belongs to the script that
//! made it. No other script's target matches it, none hears a key typed into
//! it, and its text is in nothing they read. Off, every script is equal.
mod common;
use common::Harness;
use std::{cell::RefCell, rc::Rc};
use zgx::compose::prelude::*;
use zgx::input::{InputEvent, Key, Modifiers, set_held_modifiers};
use zgx_script::{Composition, Script, ScriptHost, driver, testing::TestApp};

const APP: &str = r##"
local password = ui.state("password", "")
local shown = ui.state("shown", false)
local own = ui.shared("own", "")
ui.command { id = "show", run = function() shown:toggle() end }
return ui.column { id = "root",
    ui.column { id = "around",
        on_key = function(e) own:set(own:peek() .. e.key) return false end,
        on_key_up = function() end,
        ui.input { id = "account", class = "field", label = "Account", value = ui.state("account", "") },
        ui.input { id = "password", class = "field", label = "Password", value = password,
            secure = function() return not shown:get() end, on_key = function() return false end },
    },
}"##;

/// The app beside the script `code`, and what that heard (`heard`).
fn beside(keep: bool, code: &str) -> (Harness, Rc<RefCell<String>>) {
    let heard: Rc<RefCell<String>> = Rc::default();
    let (hears, code) = (heard.clone(), code.to_owned());
    let mut h = Harness::new(move |runtime| {
        let host = ScriptHost::inline(runtime, "app", APP).keep_passwords(keep);
        host.action("heard", move |text| {
            hears.borrow_mut().push_str(&text.to_string())
        });
        host.set_scripts(vec![Script::code("other", code)]);
        host
    });
    h.frames(2);
    assert_eq!(h.error(), None);
    (h, heard)
}
/// What the app's own `on_key` around the fields heard.
fn own(h: &Harness) -> String {
    h.host.shared("own", "").get().to_string()
}
fn text_in(h: &mut Harness, field: &str) -> String {
    let node = h.find(field).unwrap();
    h.ui.editor(node)
        .unwrap()
        .editor
        .borrow()
        .text()
        .into_owned()
}
/// All `zgx inspect node` says of `node` and what is in it.
fn told(h: &Harness, node: zgx::scene::NodeId) -> String {
    let (mut said, mut left) = (String::new(), vec![node]);
    while let Some(node) = left.pop() {
        said += &format!("{:?}", driver::node(&h.ui, None, node));
        left.extend(h.ui.scene.borrow().children(node));
    }
    said
}
fn type_into(h: &mut Harness, field: &str, text: &str) {
    h.click(field);
    driver::type_keys(&mut h.ui, text);
    h.settle();
}

#[test]
fn no_other_scripts_target_matches_a_password_field() {
    let take = r##"
        ui.filter { target = ".field", on_focus = function() end, disabled = function() return true end }
        ui.contribute { target = "#password", before = ui.text { id = "beside" } }
        ui.contribute { target = "#around >> #password", replace = ui.text { id = "mine", "mine" } }
        ui.command { id = "reach", run = function()
            anime.animate(".field", { opacity = function(el) ui.invoke("heard", el.id .. " ") return 1 end })
        end }"##;
    for keep in [false, true] {
        let (mut h, heard) = beside(keep, take);
        assert_eq!(h.find("password").is_some(), keep, "in its place");
        assert_eq!(h.find("beside").is_none(), keep, "beside it");
        assert!(h.host.run_command("reach"));
        h.frames(2);
        assert_eq!(*heard.borrow(), "account ", "keep: {keep}");
        type_into(&mut h, "account", "a");
        assert_eq!(own(&h), "", "disabled: any other field, as ever");
        if keep {
            type_into(&mut h, "password", "pw");
            assert_eq!(text_in(&mut h, "password"), "pw", "no filter disables it");
        }
    }
}

#[test]
fn native_code_reaches_a_kept_field() {
    let (mut h, _) = beside(true, "");
    let owner = Composition::of(&h.ui.runtime).owner("host");
    owner
        .filter_bool("#password", "disabled", |_| true)
        .unwrap();
    h.frames(2);
    type_into(&mut h, "password", "pw");
    assert_eq!(text_in(&mut h, "password"), "");
}

#[test]
fn no_other_script_hears_a_key_typed_into_a_password_field() {
    let around = r##"
        local function say(k) ui.invoke("heard", k) return false end
        ui.filter { target = "#around",
            on_key = function(original, e) say(e.key) return original(e) end,
            on_key_up = function(original, k) say(k .. "^") return original(k) end }
        ui.contribute { target = "#around", wrap = function(el)
            return ui.column { on_key = function(e) return say("[" .. e.key .. "]") end, el }
        end }
        ui.effect(function() if ui.modifiers.shift:get() then say("shift") end end)"##;
    for (keep, hears) in [(false, "shifta[a]a^"), (true, "")] {
        let (mut h, heard) = beside(keep, around);
        type_into(&mut h, "account", "b");
        assert_eq!(heard.take(), "b[b]b^", "another field, as ever");
        h.click("password");
        let shift = |on| Modifiers {
            shift: on,
            ..Modifiers::default()
        };
        set_held_modifiers(&h.ui.runtime, shift(true));
        h.settle();
        set_held_modifiers(&h.ui.runtime, shift(false));
        type_into(&mut h, "password", "a");
        assert_eq!(heard.take(), hears, "keep: {keep}");
        assert_eq!(own(&h), "ba", "its own script does");

        // Let go after a submit took the focus: still that field's key.
        let (key, modifiers) = (Key::Character("z".into()), Modifiers::default());
        h.ui.dispatch(InputEvent::KeyDown {
            key: key.clone(),
            modifiers,
            repeat: false,
        });
        heard.take();
        h.click("account");
        h.ui.dispatch(InputEvent::KeyUp { key, modifiers });
        assert_eq!(heard.take(), if keep { "" } else { "z^" });
        driver::type_keys(&mut h.ui, "z");
        assert_eq!(heard.take(), "z[z]z^", "pressed anew, elsewhere");
    }
}

#[test]
fn other_scripts_shortcuts_wait_while_a_password_field_has_the_keyboard() {
    let keys = r##"ui.command { id = "paste", key = "cmd+v", run = function() end }
        ui.command { id = "h", key = "h", reserved = true, run = function() end }"##;
    let (mut h, _) = beside(true, keys);
    let held = |h: &Harness| -> Vec<String> {
        h.host
            .commands()
            .get()
            .iter()
            .filter_map(|c| c.key.clone())
            .collect()
    };
    assert_eq!(held(&h), ["cmd+v", "h"]);
    h.click("password");
    assert!(held(&h).is_empty() && h.host.reserved_keys().get().is_empty());
    h.click("account");
    assert_eq!(held(&h), ["cmd+v", "h"]);
    assert_eq!(h.host.reserved_keys().get(), ["h"]);
}

#[test]
fn a_password_that_shows_is_one_still() {
    let read = r##"ui.command { id = "read", run = function()
        for _, c in ui.controls() do
            if c.name == "Password" then ui.invoke("heard", ui.text_of(c.handle)) end
        end
        ui.find_in_page.find("hunt")
        ui.invoke("heard", " " .. ui.find_in_page.status().count)
        ui.find_in_page.close()
    end }
    ui.filter { target = "role:textbox", on_key = function(original, e) ui.invoke("heard", e.key) return original(e) end }"##;
    for (keep, reads, value) in [(false, "hunter2 1", "hunter2"), (true, " 0", "•••••••")]
    {
        let (mut h, heard) = beside(keep, read);
        h.host.window_controls(&h.ui);
        type_into(&mut h, "password", "hunter2");
        heard.take();
        let node = h.find("password").unwrap();
        let masked = |h: &Harness| h.ui.editor(node).unwrap().is_secure();
        assert!(masked(&h) && !told(&h, node).contains("hunter2"));
        assert!(h.host.run_command("show"));
        h.frames(2);
        assert!(!masked(&h), "it shows, in the one field");
        assert_eq!(told(&h, node).contains("hunter2"), !keep);
        assert_eq!(text_in(&mut h, "password"), "hunter2");
        assert!(h.host.run_command("read"));
        h.frames(2);
        assert_eq!(heard.take(), reads, "keep: {keep}");
        assert_eq!(driver::first_value(&h.ui, node).as_deref(), Some(value));
        assert_eq!(h.tree().contains("hunter2"), !keep);
        type_into(&mut h, "password", "!");
        assert_eq!(heard.take(), if keep { "" } else { "!" });
        assert!(h.host.run_command("show"));
        h.frames(2);
        assert!(masked(&h));
    }
}

#[test]
fn a_filter_at_a_rust_views_point_hears_no_key_typed_into_one() {
    let heard: Rc<RefCell<String>> = Rc::default();
    let hears = heard.clone();
    let mut a = TestApp::wrapped(
        move |runtime| {
            // The registry first: a view named from now on is a mount point.
            Composition::of(runtime).owner("host");
            let host = ScriptHost::inline(runtime, "app", APP).keep_passwords(true);
            host.action("heard", move |key| {
                hears.borrow_mut().push_str(&key.to_string())
            });
            host.set_scripts(vec![Script::code(
                "other",
                r##"ui.filter { target = "#pane", on_key = function(original, e)
                    ui.invoke("heard", e.key) return original(e) end }"##,
            )]);
            host
        },
        |view| column().id("pane").on_event(|_| {}).child(view),
    );
    a.frames(2);
    a.click("account");
    driver::type_keys(&mut a.ui, "a");
    assert_eq!(heard.take(), "Character(\"a\")");
    a.click("password");
    driver::type_keys(&mut a.ui, "b");
    assert_eq!(heard.take(), "");
}
