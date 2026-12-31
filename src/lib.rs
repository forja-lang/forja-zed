use zed_extension_api as zed;

struct ForjaExtension;

impl zed::Extension for ForjaExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let path = worktree
            .which("forja-lsp")
            .ok_or_else(|| "forja-lsp no está en PATH; compilá con `cargo build --features lsp`".to_string())?;
        Ok(zed::Command {
            command: path,
            args: vec![],
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(ForjaExtension);
