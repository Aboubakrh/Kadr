use std::os::fd::OwnedFd;

use ashpd::desktop::screencast::{
    CursorMode, OpenPipeWireRemoteOptions, Screencast, SelectSourcesOptions, SourceType, StartCastOptions,
};
use ashpd::desktop::{CreateSessionOptions, ResponseError, Session};

use crate::application::error::{AppError, AppResult};
use crate::domain::capture::CaptureMode;

fn portal_error(error: ashpd::Error) -> AppError {
    match error {
        ashpd::Error::Response(ResponseError::Cancelled) => AppError::Capture("annulé".into()),
        ashpd::Error::Response(ResponseError::Other) => AppError::Capture("refusé par le système".into()),
        ashpd::Error::PortalNotFound(_) => {
            AppError::Capture("portail introuvable : installez xdg-desktop-portal pour votre bureau".into())
        }
        other => AppError::Capture(format!("portail du système : {other}")),
    }
}

/// Session de partage d'écran ouverte pour tout un enregistrement : chaque
/// segment (pause/reprise) y ouvre sa propre connexion PipeWire.
pub struct ScreencastSession {
    proxy: Screencast,
    session: Session<Screencast>,
    node_id: u32,
}

impl ScreencastSession {
    /// Affiche le sélecteur du système (écran pour un écran ou une zone,
    /// fenêtre sinon) et attend le choix de l'utilisateur.
    pub fn open(mode: CaptureMode) -> AppResult<Self> {
        tauri::async_runtime::block_on(Self::negotiate(mode)).map_err(portal_error)
    }

    async fn negotiate(mode: CaptureMode) -> Result<Self, ashpd::Error> {
        let proxy = Screencast::new().await?;
        let session = proxy.create_session(CreateSessionOptions::default()).await?;
        match Self::select(&proxy, &session, mode).await {
            Ok(node_id) => Ok(Self { proxy, session, node_id }),
            Err(error) => {
                session.close().await.ok();
                Err(error)
            }
        }
    }

    async fn select(proxy: &Screencast, session: &Session<Screencast>, mode: CaptureMode) -> Result<u32, ashpd::Error> {
        let embedded = proxy.available_cursor_modes().await.unwrap_or_default().contains(CursorMode::EMBEDDED);
        let cursor = if embedded { CursorMode::EMBEDDED } else { CursorMode::HIDDEN };
        let sources = if mode == CaptureMode::Window { SourceType::WINDOW } else { SourceType::MONITOR };
        let options = SelectSourcesOptions::default().set_cursor_mode(cursor).set_sources(sources).set_multiple(false);
        proxy.select_sources(session, options).await?.response()?;
        let streams = proxy.start(session, None, StartCastOptions::default()).await?.response()?;
        streams.streams().first().map(|stream| stream.pipe_wire_node_id()).ok_or(ashpd::Error::NoResponse)
    }

    pub fn node_id(&self) -> u32 {
        self.node_id
    }

    /// Nouvelle connexion au serveur PipeWire, limitée au flux partagé.
    pub fn remote(&self) -> AppResult<OwnedFd> {
        let options = OpenPipeWireRemoteOptions::default();
        tauri::async_runtime::block_on(self.proxy.open_pipe_wire_remote(&self.session, options)).map_err(portal_error)
    }

    pub fn close(self) {
        // Session déjà fermée par le système (partage arrêté) : rien à faire.
        tauri::async_runtime::block_on(self.session.close()).ok();
    }
}
