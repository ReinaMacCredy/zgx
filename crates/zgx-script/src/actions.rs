//! `ui.actions { name = function(arg) … end }`: actions a script defines,
//! called as a Rust host's are (`ui.invoke(name, arg)`, `ui.action(name,
//! arg)` as a handler), by every script. A Luau app run by `zgx run` has no
//! Rust of its own: this is how its scripts offer each other what to call.
//! What the host itself registers (`ScriptHost::action`) a script beside the
//! root can't define: it would be called in the host's place.
//!
//! Defined again as a reload runs the script again.
use crate::{Actions, ScriptActions, value::Value};
use mlua::{Function, Lua, Table};
use std::rc::Rc;

pub(crate) fn install(
    lua: &Lua,
    ui: &Table,
    actions: Actions,
    scripts: ScriptActions,
) -> mlua::Result<()> {
    ui.set(
        "actions",
        lua.create_function(move |lua, table: Table| {
            crate::reloads::top_level(lua, "ui.actions");
            let (vm, root) = {
                let env = crate::node::env(lua)?;
                (env.vm.clone(), env.root)
            };
            for pair in table.pairs::<String, Function>() {
                let (name, function) = pair.map_err(|_| {
                    mlua::Error::runtime("ui.actions takes { name = function(arg) … end }")
                })?;
                let taken = actions.borrow().contains_key(&name);
                if !root && taken && !scripts.borrow().contains(&name) {
                    return Err(mlua::Error::runtime(format!(
                        "ui.actions: `{name}` is the host's own action, which a script beside \
                         the root can't define"
                    )));
                }
                let vm = vm.clone();
                let action = move |arg: Value| {
                    if let Some(vm) = vm.upgrade()
                        && let Err(error) = vm.call_as::<()>("an action's function", &function, arg)
                    {
                        vm.report(error);
                    }
                };
                scripts.borrow_mut().insert(name.clone());
                actions.borrow_mut().insert(name, Rc::new(action));
            }
            Ok(())
        })?,
    )
}
