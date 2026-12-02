use laravel::Application;
use laravel::console::{Commands, Console, clap};
use rmcp::{ServiceExt, transport::stdio};

use crate::diagnostics::Diagnostics;
use crate::{install, server::BoostServer};

pub(crate) fn register(commands: &mut Commands) {
    commands.add::<Install>().add::<Update>().add::<Start>();
}

/// Install Boost's agent guidelines, skill, and OpenCode MCP configuration.
#[derive(clap::Parser)]
#[command(name = "boost:install")]
struct Install;

#[laravel::console::command]
impl Install {
    async fn handle(self, app: &Application, console: &mut Console) -> laravel::Result<()> {
        Diagnostics::authorize(app)?;
        install::write(app.config().app.base_path.as_path())?;
        console.info("Laravel Boost installed.");
        Ok(())
    }
}

/// Refresh Boost-managed agent resources while preserving user-owned content.
#[derive(clap::Parser)]
#[command(name = "boost:update")]
struct Update;

#[laravel::console::command]
impl Update {
    async fn handle(self, app: &Application, console: &mut Console) -> laravel::Result<()> {
        Diagnostics::authorize(app)?;
        install::write(app.config().app.base_path.as_path())?;
        console.info("Laravel Boost resources updated.");
        Ok(())
    }
}

/// Serve Laravel Boost over the MCP stdio transport.
#[derive(clap::Parser)]
#[command(name = "boost:start")]
struct Start;

#[laravel::console::command(long_running)]
impl Start {
    async fn handle(self, app: &Application) -> laravel::Result<()> {
        let service = BoostServer::new(Diagnostics::new(app)?)
            .serve(stdio())
            .await
            .map_err(|error| laravel::Error::msg(format!("Laravel Boost could not start: {error}")))?;
        service
            .waiting()
            .await
            .map_err(|error| laravel::Error::msg(format!("Laravel Boost stopped unexpectedly: {error}")))?;
        Ok(())
    }
}
