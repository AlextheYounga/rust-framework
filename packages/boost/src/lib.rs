//! Local AI development context and diagnostics for Laravel for Rust applications.
//!
//! Register [`BoostServiceProvider`] in an application's provider list. The provider adds
//! `boost:install`, `boost:update`, and `boost:start` console commands. Boost refuses to run
//! outside the `local` and `testing` environments.

mod commands;
mod diagnostics;
mod install;
mod logs;
mod server;

pub use diagnostics::Diagnostics;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers Laravel Boost's development-only console commands.
#[derive(Debug)]
pub struct BoostServiceProvider;

impl ServiceProvider for BoostServiceProvider {
    fn register(&self, app: &mut Registrar) {
        commands::register(app.commands());
    }
}
