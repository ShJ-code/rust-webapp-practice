use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// 1. 定义我们想在全局共享的状态（这里用一个简单的计数器模拟数据库）
#[derive(Clone)]
struct AppState {
    // Arc 和 Mutex 用于在多线程环境中安全地修改数据
    user_counter: Arc<Mutex<u64>>,
}

// 2. 定义前端传过来的 JSON 数据结构（需要反序列化 Deserialize）
#[derive(Deserialize)]
struct CreateUserRequest {
    username: String,
}

// 3. 定义返回给前端的 JSON 数据结构（需要序列化 Serialize）
#[derive(Serialize)]
struct UserResponse {
    id: u64,
    username: String,
}

// --- 处理器 (Handlers) 开始 ---

// 处理器 A: 简单的纯文本响应
async fn welcome() -> &'static str {
    "欢迎来到 Axum 简易应用！"
}

// 处理器 B: 使用 Path 提取器获取 URL 里的动态 ID
async fn get_user_by_id(Path(id): Path<u64>) -> String {
    format!("您正在查询 ID 为 {} 的用户", id)
}

// 处理器 C: 使用 State 提取器修改全局数据，并用 Json 提取器接收和返回 JSON
async fn create_user(
    State(state): State<AppState>,            // 提取全局状态
    Json(payload): Json<CreateUserRequest>,   // 自动解析请求体为结构体
) -> Json<UserResponse> {                      // 自动把返回值转为 JSON 响应
    let mut counter = state.user_counter.lock().unwrap();
    *counter += 1; // 模拟生成自增 ID

    let new_user = UserResponse {
        id: *counter,
        username: payload.username,
    };

    Json(new_user) // 用 Json 包裹返回
}

// --- 主函数：把零件组装起来 ---
#[tokio::main]
async fn main() {
    // 初始化我们的共享状态
    let shared_state = AppState {
        user_counter: Arc::new(Mutex::new(0)),
    };

    // 组装路由
    let app = Router::new()
        .route("/", get(welcome))                      // GET /
        .route("/user/{id}", get(get_user_by_id))       // GET /user/123
        .route("/user", post(create_user))             // POST /user
        .with_state(shared_state);                     // 将状态注入到所有路由中

    // 绑定本地 3000 端口
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    
    println!("服务已启动，正在监听 http://127.0.0.1:3000");
    
    // 启动服务运行
    axum::serve(listener, app).await.unwrap();
}