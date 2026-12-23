//! `sticky_top` as scripts write it: on an element it holds in its scroll
//! view; on a `ui.list` it stays the inset of the list's own sticky rows.
mod common;

use common::Harness;
use zgx_script::ScriptHost;

/// Where `id` shows, after a frame's flush has placed what sticks.
fn y(h: &mut Harness, id: &str) -> f32 {
    h.frames(2);
    h.ui.scene.borrow_mut().flush();
    let node = h.find(id).unwrap();
    h.ui.scene.borrow().bounds(node).y
}

#[test]
fn sticky_top_holds_an_element_and_follows_a_state() {
    let mut h = Harness::inline(
        r##"local offset = ui.state("offset", 0)
        local inset = ui.state("inset", 4)
        ui.command { id = "down", run = function() offset:set(50) end }
        ui.command { id = "more", run = function() inset:set(10) end }
        return ui.scroll { w = 100, h = 100, offset = offset,
            ui.column {
                ui.div { w = 100, h = 30 },
                ui.div { id = "head", w = 100, h = 20, sticky_top = inset },
                ui.div { w = 100, h = 400 },
            },
        }"##,
    );
    assert_eq!(y(&mut h, "head"), 30.);
    assert!(h.host.run_command("down"));
    assert_eq!(y(&mut h, "head"), 4.);
    assert!(h.host.run_command("more"));
    assert_eq!(y(&mut h, "head"), 10.);
    assert_eq!(h.error(), None);
}

/// Sections from `ui.each`, each with its header: the shape headers take.
#[test]
fn each_section_holds_its_header_in_turn() {
    let mut h = Harness::inline(
        r##"local offset = ui.state("offset", 0)
        local names = ui.state("names", { "a", "b" })
        ui.command { id = "down", run = function() offset:set(50) end }
        ui.command { id = "on", run = function() offset:set(190) end }
        return ui.scroll { w = 100, h = 100, offset = offset,
            ui.each(names, function(name)
                return ui.column { h = 200,
                    ui.div { id = name, w = 100, h = 20, sticky_top = 0 },
                }
            end),
        }"##,
    );
    assert_eq!(y(&mut h, "a"), 0.);
    assert!(h.host.run_command("down"));
    assert_eq!(y(&mut h, "a"), 0.);
    assert_eq!(y(&mut h, "b"), 150.);
    assert!(h.host.run_command("on"));
    assert_eq!(y(&mut h, "a"), -10., "the next section pushes it out");
    assert_eq!(y(&mut h, "b"), 10.);
    assert_eq!(h.error(), None);
}

/// A list places its rows by translation: a header holds in any of them,
/// not in the first alone.
#[test]
fn each_row_of_a_measured_list_holds_its_header() {
    let mut h = Harness::inline(
        r##"local offset = ui.state("offset", 0)
        ui.command { id = "down", run = function() offset:set(50) end }
        ui.command { id = "on", run = function() offset:set(250) end }
        ui.command { id = "out", run = function() offset:set(390) end }
        return ui.list { w = 100, h = 100, offset = offset, measured = true, height = 200, count = 4,
            row = function(i)
                return ui.column { h = 200, ui.div { id = "row-" .. i, w = 100, h = 20, sticky_top = 4 } }
            end }"##,
    );
    assert_eq!(y(&mut h, "row-1"), 4.);
    assert_eq!(y(&mut h, "row-2"), 200.);
    assert!(h.host.run_command("down"));
    assert_eq!(y(&mut h, "row-1"), 4.);
    assert_eq!(y(&mut h, "row-2"), 150.);
    assert!(h.host.run_command("on"));
    assert_eq!(y(&mut h, "row-2"), 4.);
    assert_eq!(y(&mut h, "row-3"), 150.);
    assert!(h.host.run_command("out"));
    assert_eq!(y(&mut h, "row-2"), -10., "the row's end pushes it out");
    assert_eq!(h.error(), None);
}

/// What sticks is placed before a frame tells what observes geometry: a mark
/// just over a header, outside its section until the header holds, shows
/// from then on however far each frame scrolls.
#[test]
fn a_held_header_is_observed_where_this_frame_holds_it() {
    let mut h = Harness::inline(
        r##"local offset = ui.state("offset", 0)
        local seen = ui.state("seen", "")
        ui.command { id = "on", run = function() offset:set(offset:peek() + 60) end }
        return ui.column {
            ui.text { id = "seen", "{seen}" },
            ui.scroll { w = 100, h = 100, offset = offset,
                ui.div { w = 100, h = 40 },
                ui.column { h = 600, overflow = "hidden",
                    ui.div { w = 100, h = 20, sticky_top = 26,
                        ui.div { absolute = true, top = -2, left = 0, w = 1, h = 1,
                            on_visible = function(on) seen:set(seen:peek() .. (if on then "held " else "free ")) end },
                    },
                },
                ui.div { w = 100, h = 600 },
            },
        }"##,
    );
    for _ in 0..5 {
        h.frames(2);
        h.ui.scene.borrow_mut().flush();
        assert!(h.host.run_command("on"));
    }
    h.frames(2);
    assert_eq!(h.text("seen"), "free held ");
    assert_eq!(h.error(), None);
}

/// Scripts that may add at any element hold each in a node laid out in its
/// place: a header still holds inside its section, not in that node alone.
#[test]
fn a_header_holds_in_its_section_where_scripts_may_add_beside_it() {
    let adds = r##"ui.contribute { target = ".session", after = ui.text { "Mark" } }"##;
    let mut h = Harness::new(|runtime| {
        let host = ScriptHost::inline(
            runtime,
            "app",
            r##"local offset = ui.state("offset", 0)
            ui.command { id = "down", run = function() offset:set(50) end }
            ui.command { id = "out", run = function() offset:set(190) end }
            return ui.scroll { w = 100, h = 100, offset = offset,
                ui.column { h = 200, relative = true,
                    ui.div { id = "head", absolute = true, top = 0, right = 0, w = 40, h = 20, sticky_top = 4 },
                },
                ui.div { w = 100, h = 400 },
            }"##,
        );
        host.set_scripts(vec![zgx_script::Script::code("marks.luau", adds)]);
        host
    });
    assert_eq!(y(&mut h, "head"), 4.);
    assert!(h.host.run_command("down"));
    assert_eq!(y(&mut h, "head"), 4.);
    assert!(h.host.run_command("out"));
    assert_eq!(y(&mut h, "head"), -10., "the section's end pushes it out");
    assert_eq!(h.error(), None);
}

#[test]
fn on_a_list_it_is_the_inset_of_the_rows_not_a_place() {
    let mut h = Harness::inline(
        r##"local offset = ui.state("offset", 0)
        ui.command { id = "down", run = function() offset:set(50) end }
        return ui.scroll { w = 100, h = 100, offset = offset,
            ui.list { id = "list", w = 100, h = 60, sticky_top = 4,
                heights = { 20, 20, 20, 20, 20, 20 }, sticky = { 1 },
                row = function(i) return ui.div { h = 20 } end },
            ui.div { w = 100, h = 400 },
        }"##,
    );
    h.frames(2);
    assert!(h.host.run_command("down"));
    assert_eq!(
        y(&mut h, "list"),
        -50.,
        "the list scrolls away as any child"
    );
    assert_eq!(h.error(), None);
}
