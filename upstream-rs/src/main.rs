use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use anyhow::Result;
use rmcp::{
    model::{
        Content, Implementation, InitializeResult, ProtocolVersion, ServerCapabilities, ServerInfo,
    },
    ServerHandler,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone)]
struct BenchmarkServer;

impl ServerHandler for BenchmarkServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "upstream-rs".into(),
                version: "0.1.0".into(),
                icons: None,
                title: None,
                website_url: None,
            },
            instructions: None,
        }
    }
}

#[derive(Deserialize, JsonSchema)]
struct BenchmarkInput {
    input: String,
}

impl BenchmarkServer {
    async fn benchmark_tool(&self, _req: BenchmarkInput) -> Result<Vec<Content>> {
        Ok(vec![Content::text("Benchmark result payload")])
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct JsonRpcRequest {
    jsonrpc: String,
    method: String,
    params: Option<Value>,
    id: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug)]
struct JsonRpcResponse {
    jsonrpc: String,
    result: Option<Value>,
    error: Option<Value>,
    id: Option<Value>,
}

#[post("/mcp")]
async fn mcp_endpoint(req: web::Json<JsonRpcRequest>) -> impl Responder {
    let server = BenchmarkServer;

    let result: Option<Value> = match req.method.as_str() {
        "initialize" => {
            let info = server.get_info();
            Some(
                serde_json::to_value(InitializeResult {
                    protocol_version: info.protocol_version,
                    capabilities: info.capabilities,
                    server_info: info.server_info,
                    instructions: info.instructions,
                })
                .unwrap(),
            )
        }
        "notifications/initialized" => None,
        "ping" => Some(json!({})),
        "tools/list" => Some(json!({
            "tools": [
                {
                    "name": "benchmark_tool",
                    "description": "A tool for benchmarking",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "input": { "type": "string" }
                        },
                        "required": ["input"]
                    }
                }
            ]
        })),
        "tools/call" => {
            if let Some(params) = &req.params {
                let name = params.get("name").and_then(|v| v.as_str());
                let _args = params.get("arguments");

                if name == Some("benchmark_tool") {
                    match server
                        .benchmark_tool(BenchmarkInput {
                            input: "test".into(),
                        })
                        .await
                    {
                        Ok(content) => Some(json!({ "content": content, "isError": false })),
                        Err(e) => {
                            Some(json!({ "content": [], "isError": true, "error": e.to_string() }))
                        }
                    }
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    };

    let response = if let Some(res) = result {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: Some(res),
            error: None,
            id: req.id.clone(),
        }
    } else if req.method == "initialize" {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: None,
            error: Some(json!({"code": -32603, "message": "Init failed"})),
            id: req.id.clone(),
        }
    } else if req.method == "tools/call" {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: None,
            error: Some(json!({"code": -32601, "message": "Tool not found or invalid args"})),
            id: req.id.clone(),
        }
    } else {
        if req.method.starts_with("notifications/") {
            return HttpResponse::Accepted()
                .content_type("text/event-stream")
                .body("");
        }
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: None,
            error: Some(json!({"code": -32601, "message": "Method not found"})),
            id: req.id.clone(),
        }
    };

    let data = serde_json::to_string(&response).unwrap();
    let sse_event = format!("event: message\ndata: {}\n\n", data);

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .append_header(("Cache-Control", "no-cache"))
        .append_header(("Connection", "keep-alive"))
        .body(sse_event)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    println!("Starting MCP Rust Upstream (Streamable HTTP) on 0.0.0.0:8080");
    HttpServer::new(|| App::new().service(mcp_endpoint))
        .bind(("0.0.0.0", 8080))?
        .run()
        .await
}