use zed_extension_api as zed;

struct NetcoredbgExtension;

impl zed::Extension for NetcoredbgExtension {
    fn new() -> Self {
        Self
    }

    fn get_dap_binary(
        &mut self,
        _adapter_name: String,
        config: zed::DebugTaskDefinition,
        user_provided_debug_adapter_path: Option<String>,
        _worktree: &zed::Worktree,
    ) -> Result<zed::DebugAdapterBinary, String> {
        let command = user_provided_debug_adapter_path.unwrap_or_else(|| "netcoredbg".to_string());

        let config_json: serde_json::Value = serde_json::from_str(&config.config)
            .map_err(|e| format!("Invalid JSON in config.config: {}", e))?;

        let program = config_json
            .get("program")
            .and_then(|v| v.as_str())
            .ok_or("Missing or invalid 'program' in debug config")?;

        let args = config_json
            .get("args")
            .cloned()
            .unwrap_or_else(|| serde_json::json!([]));

        let cwd = config_json
            .get("cwd")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        Ok(zed::DebugAdapterBinary {
            command: Some(command),
            arguments: vec![
                "--interpreter=vscode".into(),
                "--server".into(),
                "--".into(),
            ],
            envs: vec![],
            cwd: cwd.clone(),
            connection: None,
            request_args: zed::StartDebuggingRequestArguments {
                request: zed::StartDebuggingRequestArgumentsRequest::Launch,
                configuration: serde_json::to_string(&serde_json::json!({
                    "name": config.label,
                    "type": "coreclr",
                    "request": "launch",
                    "program": program,
                    "args": args,
                    "cwd": cwd.unwrap_or_else(|| ".".to_string()),
                }))
                .map_err(|e| format!("Failed to serialize debug configuration: {}", e))?,
            },
        })
    }
}

zed::register_extension!(NetcoredbgExtension);
