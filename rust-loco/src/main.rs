//! XQ Protocol - Loco Implementation
//!
//! A sample implementation of the XQ protocol using Loco (Rails-like Rust framework).
//!
//! Loco provides:
//! - MVC architecture
//! - Database migrations
//! - Background jobs
//! - Mailers
//! - CLI tools

use loco_rs::prelude::*;

mod controllers;

pub struct App;

#[async_trait::async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        "xq-loco"
    }

    fn app_version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    async fn boot(mode: StartMode, environment: &Environment) -> Result<BootResult> {
        create_app::<Self>(mode, environment).await
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes()
            .add_route(controllers::health::routes())
            .add_route(controllers::nodeinfo::routes())
            .add_route(controllers::webfinger::routes())
            .add_route(controllers::actor::routes())
            .add_route(controllers::inbox::routes())
            .add_route(controllers::outbox::routes())
    }
}

#[tokio::main]
async fn main() -> eyre::Result<()> {
    println!("🚀 XQ Loco server starting...");
    
    // Note: In a full Loco app, you would use the CLI:
    // cargo loco start
    //
    // For this example, we show the basic structure.
    // The actual startup is handled by Loco's CLI.
    
    Ok(())
}
