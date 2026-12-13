//! No subprocesses or shell parsing. Only the sink differs from the CLI.
use super::*;
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
};
use serde::Deserialize;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
enum Arguments {
    Text(String),
    Argv(Vec<String>),
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Request {
    /// CLI arguments excluding opendocs. Use an array for literal spaces.
    command: Arguments,
}
struct Capture;
impl Sink for Capture {
    type Output = CallToolResult;
    const MCP: bool = true;
    fn images(self, mut r: Response<verbs::images::Images>) -> CallToolResult {
        let content = r.data.as_mut().and_then(|d| d.content.take());
        let mut reply = self.send(r);
        if let Some((data, mime)) = content {
            reply.content.push(ContentBlock::image(data, mime));
        }
        reply
    }
    fn shot(self, mut r: Response<verbs::render::Shot>) -> CallToolResult {
        let png = r.data.as_mut().and_then(|d| d.png.take());
        let mut reply = self.send(r);
        if let Some(data) = png {
            reply.content.push(ContentBlock::image(data, "image/png"));
        }
        reply
    }
    fn send<T: serde::Serialize + output::Render>(self, r: Response<T>) -> CallToolResult {
        let data = vec![ContentBlock::text(r.json())];
        if r.exit == Exit::Ok {
            CallToolResult::success(data)
        } else {
            CallToolResult::error(data)
        }
    }
}
fn execute(args: Arguments) -> CallToolResult {
    let args = match args {
        Arguments::Argv(v) => v,
        Arguments::Text(s) => s.split_whitespace().map(String::from).collect(),
    };
    match Cli::try_parse_from(std::iter::once("opendocs".into()).chain(args)) {
        Ok(cli) => cli.dispatch(Capture),
        Err(e) if is_help(&e) => CallToolResult::success(vec![ContentBlock::text(e.to_string())]),
        Err(e) => Capture.send(Response::<()>::from(Err(CliError::usage(
            "USAGE",
            strip_ansi(&e.render().to_string()),
        )))),
    }
}
#[derive(Clone)]
struct Server {
    tool_router: ToolRouter<Self>,
}
#[tool_router]
impl Server {
    #[tool(
        description = "Run opendocs CLI arguments on local files. Use an argv array for text and paths. Outline for stable ids. Use read FILE --image-refs, then images FILE ID for native image content. Validation passing is NOT delivery. Run validate, render and inspect the screenshot. If unavailable, report not visually verified."
    )]
    async fn opendocs(&self, Parameters(req): Parameters<Request>) -> CallToolResult {
        tokio::task::spawn_blocking(move || execute(req.command))
            .await
            .unwrap_or_else(|e| {
                Capture.send(Response::<()>::from(Err(CliError::new(
                    "WORKER",
                    e.to_string(),
                ))))
            })
    }
}
#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }
}
pub fn serve() -> ExitCode {
    let result = tokio::runtime::Runtime::new()
        .map_err(|e| e.to_string())
        .and_then(|rt| {
            rt.block_on(async {
                let server = Server {
                    tool_router: Server::tool_router(),
                };
                let service = server
                    .serve(rmcp::transport::stdio())
                    .await
                    .map_err(|e| e.to_string())?;
                service.waiting().await.map_err(|e| e.to_string())
            })
        });
    if let Err(e) = result {
        eprintln!("MCP: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
