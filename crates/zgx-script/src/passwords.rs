//! Password fields kept to the script that made them
//! (`ScriptHost::keep_passwords`): which are mounted, whose each is and
//! which has the keyboard. A field is here only while its host keeps them,
//! so nothing asks for the switch again.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use zgx::compose::{NodeHandle, View};
use zgx::input::{EventContext, EventPhase, InputEvent, Key};
use zgx::reactive::{Runtime, Signal};
use zgx::scene::{NodeId, Scene};
use zgx::widgets::Ui;

use crate::Vm;

/// A script, by its VM's address: what tells one from another here.
pub(crate) type Who = *const ();
pub(crate) fn who(vm: &Weak<Vm>) -> Who {
    vm.as_ptr().cast()
}

/// A mounted password field, and the script that made it.
struct Field {
    /// Node ids are a window's own: another's may be equal.
    scene: Weak<RefCell<Scene>>,
    node: NodeId,
    /// Weak: it keeps the address its own (`who`), not the script alive.
    vm: Weak<Vm>,
    /// The script's name, none for the root's (as `ui.command` keeps it).
    script: Option<Rc<str>>,
}

impl PartialEq for Field {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node && Weak::ptr_eq(&self.scene, &other.scene)
    }
}

pub(crate) struct Passwords {
    fields: RefCell<Vec<Rc<Field>>>,
    typing: Signal<Option<Rc<Field>>>,
    /// The keys pressed in a field and not let go yet: a submit moves the
    /// focus before the last one comes up, elsewhere.
    held: RefCell<Vec<(String, Rc<Field>)>>,
}
impl Passwords {
    pub(crate) fn of(runtime: &Runtime) -> Rc<Passwords> {
        runtime.extension(|runtime| Passwords {
            fields: RefCell::default(),
            typing: runtime.signal(None),
            held: RefCell::default(),
        })
    }
    fn field(&self, scene: &Rc<RefCell<Scene>>, node: NodeId) -> Option<Rc<Field>> {
        self.fields
            .borrow()
            .iter()
            .find(|f| f.node == node && std::ptr::eq(f.scene.as_ptr(), Rc::as_ptr(scene)))
            .cloned()
    }
    /// Whether another script's field than `vm`'s has the keyboard,
    /// followed.
    pub(crate) fn typing_elsewhere(&self, vm: &Weak<Vm>) -> bool {
        let typing = self.typing.get();
        typing.is_some_and(|field| who(&field.vm) != who(vm))
    }
    /// The script whose field has the keyboard, by name (none inside: the
    /// root's), followed.
    pub(crate) fn typing(&self) -> Option<Option<Rc<str>>> {
        self.typing.get().map(|field| field.script.clone())
    }
    fn hear(&self, field: &Rc<Field>, cx: &EventContext) {
        if cx.phase != EventPhase::Target {
            return;
        }
        match &cx.event {
            InputEvent::Focus => {
                self.typing.set(Some(field.clone()));
            }
            InputEvent::Blur => self.leave(field),
            InputEvent::KeyDown { key, .. } => {
                let key = pressed(cx, key);
                let mut held = self.held.borrow_mut();
                held.retain(|(k, _)| *k != key);
                held.push((key, field.clone()));
            }
            InputEvent::KeyUp { key, .. } => {
                let key = pressed(cx, key);
                self.held.borrow_mut().retain(|(k, _)| *k != key);
            }
            _ => {}
        }
    }
    fn leave(&self, field: &Rc<Field>) {
        if self
            .typing
            .with_untracked(|typing| typing.as_ref() == Some(field))
        {
            self.typing.set(None);
        }
    }
}
/// The key itself, whatever it types: `a` goes down and `A` comes up.
fn pressed(cx: &EventContext, key: &Key) -> String {
    match cx.key_code() {
        Some(code) => code.to_owned(),
        None => format!("{key:?}").to_lowercase(),
    }
}

/// `view`, a password input's, known as `vm`'s while it is mounted.
pub(crate) fn kept(view: View, vm: &Rc<Vm>) -> View {
    let vm = Rc::downgrade(vm);
    view.on_mount(move |handle| {
        let (Some(ui), Some(owner)) = (handle.ui(), vm.upgrade()) else {
            return;
        };
        let passwords = Passwords::of(&owner.runtime);
        let env = owner.lua.app_data_ref::<crate::node::Env>();
        let field = Rc::new(Field {
            scene: Rc::downgrade(&ui.scene),
            node: handle.node(),
            vm,
            script: env.filter(|env| !env.root).map(|env| env.owner.clone()),
        });
        passwords.fields.borrow_mut().push(field.clone());
        if ui.input.focused() == Some(field.node) {
            passwords.typing.set(Some(field.clone()));
        }
        let (hears, heard) = (passwords.clone(), field.clone());
        handle.on_event(move |cx| hears.hear(&heard, cx));
        handle.retain(Mounted(passwords, field));
    })
}
struct Mounted(Rc<Passwords>, Rc<Field>);
impl Drop for Mounted {
    fn drop(&mut self) {
        self.0.fields.borrow_mut().retain(|f| *f != self.1);
        self.0.leave(&self.1);
    }
}

thread_local! {
    /// While a key typed into a password field is handled: whose field.
    static TYPED_INTO: Cell<Who> = const { Cell::new(std::ptr::null()) };
}
/// Whether the key handled now was typed into another script's field.
pub(crate) fn kept_from(vm: &Weak<Vm>) -> bool {
    let into = TYPED_INTO.get();
    !into.is_null() && into != who(vm)
}
/// While one lives, `kept_from` answers for its key.
pub(crate) struct Typed {
    field: Rc<Field>,
    before: Who,
}
impl Typed {
    /// If `cx` is a key going to a password field of the window's, or let
    /// go after it was pressed in one.
    pub(crate) fn of(
        cx: &EventContext,
        runtime: &Runtime,
        scene: impl FnOnce() -> Option<Rc<RefCell<Scene>>>,
    ) -> Option<Typed> {
        let (key, down) = match &cx.event {
            InputEvent::KeyDown { key, .. } => (key, true),
            InputEvent::KeyUp { key, .. } => (key, false),
            _ => return None,
        };
        let passwords = runtime.existing_extension::<Passwords>()?;
        let field = match scene().and_then(|scene| passwords.field(&scene, cx.target)) {
            Some(field) => field,
            None => {
                let mut held = passwords.held.borrow_mut();
                let key = pressed(cx, key);
                let at = held.iter().position(|(k, _)| *k == key)?;
                // Pressed anew, elsewhere: that field's no longer.
                if down {
                    held.remove(at);
                    return None;
                }
                held[at].1.clone()
            }
        };
        let before = TYPED_INTO.replace(who(&field.vm));
        Some(Typed { field, before })
    }
    pub(crate) fn elsewhere(&self, vm: &Rc<Vm>) -> bool {
        !std::ptr::eq(self.field.vm.as_ptr(), Rc::as_ptr(vm))
    }
}
impl Drop for Typed {
    fn drop(&mut self) {
        TYPED_INTO.set(self.before);
    }
}

/// The password fields mounted in `ui`: all, or those another script than
/// `but` made.
pub(crate) fn fields(ui: &Ui, but: Option<Who>) -> Vec<NodeId> {
    let Some(passwords) = ui.runtime.existing_extension::<Passwords>() else {
        return Vec::new();
    };
    let fields = passwords.fields.borrow();
    fields
        .iter()
        .filter(|f| std::ptr::eq(f.scene.as_ptr(), Rc::as_ptr(&ui.scene)))
        .filter(|f| but.is_none_or(|script| who(&f.vm) != script))
        .map(|f| f.node)
        .collect()
}
/// Whether the element at `handle` is a password field another script than
/// `script` made.
pub(crate) fn elsewhere(runtime: &Runtime, handle: &NodeHandle, script: Who) -> bool {
    runtime
        .existing_extension::<Passwords>()
        .zip(handle.scene())
        .and_then(|(passwords, scene)| passwords.field(&scene, handle.node()))
        .is_some_and(|field| who(&field.vm) != script)
}
