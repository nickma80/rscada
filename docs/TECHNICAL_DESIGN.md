# RScada 技术架构设计文档

## 1. 架构概览

RScada 采用 **编辑器 (Editor)** 与 **运行时 (Runtime)** 分离的双应用架构，基于 **领域驱动设计 (DDD)** 思想进行分层与模块化。系统核心基于 Rust 生态，利用其内存安全与并发特性保障工业级可靠性。

### 1.1 系统上下文
*   **Editor**: 负责工程配置、画面组态、设备定义。产出物为“发布包”或同步至数据库；不提供登录，仅编辑并存储用户与权限配置。
*   **Runtime**: 负责加载配置、驱动设备通信、执行报警逻辑、持久化数据及提供操作界面；打开工程后根据工程配置决定是否需要登录。
*   **SurrealDB**: 统一存储引擎，承载配置数据 (Document) 与历史时序数据 (Time Series)。

## 2. 技术栈选型

| 模块 | 技术选型 | 说明 |
| :--- | :--- | :--- |
| **编程语言** | Rust (2024 Edition) | 核心开发语言 |
| **UI 框架** | Slint (Native) | 跨平台桌面 UI，高性能渲染 |
| **异步运行时** | Tokio | 异步 I/O 调度，驱动并发采集 |
| **数据库** | SurrealDB (Embedded/Server) | 多模型数据库，支持关系、文档及图结构 |
| **序列化** | Serde (JSON/Bincode) | 数据交换格式 |
| **日志监控** | Tracing + Tracing-subscriber | 结构化日志与性能追踪 |
| **脚本引擎** | Boa (JS) 或 Rhai | 运行时动态脚本逻辑支持 |
| **通信协议** | tokio-modbus, rumqttc, opcua | 各类工业协议的 Rust 原生实现 |

## 3. 领域驱动设计 (DDD) 架构

系统遵循标准的四层架构：

```mermaid
graph TD
    UI[用户接口层 (Interface Layer)] --> App[应用层 (Application Layer)]
    App --> Domain[领域层 (Domain Layer)]
    Infrastructure[基础设施层 (Infrastructure Layer)] -.-> Domain
    Infrastructure -.-> App
```

### 3.1 领域层 (Domain Layer)
*核心业务逻辑，不依赖具体技术实现。*

#### 3.1.1 限界上下文 (Bounded Contexts)
1.  **配置上下文 (Configuration Context)**: 关注工程结构、设备定义、画面布局。
2.  **采集上下文 (Acquisition Context)**: 关注连接管理、数据轮询、协议解析。
3.  **监控上下文 (Monitoring Context)**: 关注实时状态更新、报警触发、历史归档。
4.  **身份认证上下文 (Identity Context)**: 关注用户、角色、权限校验。

#### 3.1.2 核心领域对象
*   **Project (Aggregate Root)**: 工程聚合根，包含项目元数据、全局配置。
*   **Device (Aggregate Root)**: 设备实体，包含 `ProtocolConfig` (值对象) 和 `Tag` 列表。
*   **Tag (Entity)**: 最小数据单元，拥有属性 `Address`, `DataType`, `AccessMode`。
*   **TagValue (Value Object)**: 不可变对象，包含 `Value`, `Quality`, `Timestamp`。
*   **AlarmRule (Entity)**: 报警规则，定义触发条件 (Threshold, State)。
*   **View (Aggregate Root)**: 画面定义，包含组件树结构。
*   **User (Entity)**: 用户凭证、关联角色。
*   **Role (Value Object/Entity)**: 权限集合 (Permission Set)。
*   **AuthPolicy (Value Object)**: 认证策略，字段示例：`require_login: bool`, `auto_login_user: Option<UserId>`。
*   **StorageConfig (Value Object)**: 存储配置，支持两种模式：`Embedded { file_path }` 与 `Service { endpoint, credentials }`。

### 3.2 应用层 (Application Layer)
*协调领域对象，执行业务用例。*

*   **EditorAppService**:
    *   `create_project()`
    *   `add_device()`
    *   `publish_project()`: 将配置上下文的聚合根序列化并传输给运行时。
*   **RuntimeAppService**:
    *   `load_project()`: 初始化领域模型。
    *   `start_acquisition()`: 启动采集调度器。
    *   `process_alarm()`: 评估报警规则。
    *   `init_storage()`: 根据 `StorageConfig` 选择嵌入式文件或连接独立 SurrealDB 服务。
    *   `init_auth()`: 根据 `AuthPolicy` 决定是否要求登录、是否自动登录。
*   **AuthService**:
    *   `login()`: 用户认证。
    *   `check_permission()`: 鉴权。

### 3.3 基础设施层 (Infrastructure Layer)
*提供技术实现支撑。*

*   **Repository Impl**: `SurrealDeviceRepository`, `SurrealHistoryRepository`。
*   **Driver Adapters**: 实现 `Driver` Trait，适配 Modbus, S7 等协议。
*   **Event Bus**: 基于 `tokio::sync::broadcast` 实现进程内消息分发。
*   **System Logger**: 基于 `tracing` 实现文件日志轮转与记录。
*   **Storage Adapter**: `EmbeddedSurrealAdapter` 与 `ServiceSurrealAdapter`，通过统一接口供应用层选择；运行时仅使用一个后端（文件或服务），不维护双写或双库。

### 3.4 用户接口层 (Interface Layer)
*   **Slint UI**: 绑定应用层提供的 View Model，响应用户交互。
*   **CLI/API**: 提供无头模式下的控制接口。

## 4. 模块划分 (Workspace Structure)

```text
rscada/
├── Cargo.toml              # Workspace 配置
├── rscada-core/            # [Shared Kernel] 领域模型、通用 Trait、工具类
├── rscada-editor/          # [App] 编辑器应用 (Slint UI, Config Logic)
├── rscada-runtime/         # [App] 运行时应用 (DAQ Engine, Monitoring UI)
└── rscada-drivers/         # [Infra] 协议驱动实现 (Modbus, S7, MQTT...)
```

## 5. 详细设计

### 5.1 数据流架构
1.  **采集**: `Driver` 线程周期性读取硬件，生成 `RawData`。
2.  **标准化**: `DataProcessor` 将 `RawData` 转换为 `TagValue` (值对象)。
3.  **分发**: 通过 `EventBus` 广播 `TagChangedEvent`。
4.  **消费**:
    *   **RealtimeDB (In-Memory, 可选缓存)**: 更新内存快照，供 UI 刷新；不承担持久化职责。
    *   **AlarmEngine**: 检查是否触发报警。
    *   **HistoryService**: 写入 SurrealDB (根据配置的死区/频率)。

> 说明：运行时仅选择一个存储后端（文件或服务）。若选择服务模式，启动时将工程包中的 `project.surrealdb` 数据同步导入至服务端，之后所有读写均指向服务端。`RealtimeDB` 仅在需要作为内存缓存时启用，不维护第二份持久化数据。

### 5.2 存储模型 (SurrealDB)

```sql
-- 设备配置表
DEFINE TABLE device SCHEMAFULL;
DEFINE FIELD name ON TABLE device TYPE string;
DEFINE FIELD protocol ON TABLE device TYPE object;

-- 标签定义表
DEFINE TABLE tag SCHEMAFULL;
DEFINE FIELD device ON TABLE tag TYPE record(device);
DEFINE FIELD address ON TABLE tag TYPE string;

-- 历史数据表 (Time Series)
DEFINE TABLE history SCHEMAFULL;
DEFINE FIELD tag_id ON TABLE history TYPE record(tag);
DEFINE FIELD val ON TABLE history TYPE any;
DEFINE FIELD q ON TABLE history TYPE int; -- Quality
DEFINE FIELD ts ON TABLE history TYPE datetime;

-- 报警记录表
DEFINE TABLE alarm_log SCHEMAFULL;

-- 用户表
DEFINE TABLE user SCHEMAFULL;
DEFINE FIELD username ON TABLE user TYPE string;
DEFINE FIELD password_hash ON TABLE user TYPE string;
DEFINE FIELD role ON TABLE user TYPE string; -- 'operator', 'engineer', 'admin', 'supervisor'

-- 审计日志
DEFINE TABLE audit_log SCHEMAFULL;

-- 元数据 (工程包)
DEFINE TABLE metadata SCHEMAFULL;
DEFINE FIELD name ON TABLE metadata TYPE string;
DEFINE FIELD version ON TABLE metadata TYPE string;
DEFINE FIELD updated_at ON TABLE metadata TYPE datetime;
```

### 5.3 驱动抽象 (Driver Trait)

```rust
#[async_trait]
pub trait Driver: Send + Sync {
    /// 连接设备
    async fn connect(&mut self) -> Result<()>;
    
    /// 读取一组标签
    async fn read_tags(&mut self, tags: &[Tag]) -> Result<Vec<TagValue>>;
    
    /// 写入标签
    async fn write_tag(&mut self, tag: &Tag, value: Value) -> Result<()>;
    
    /// 获取驱动健康状态
    fn health(&self) -> DriverStatus;
}
```

### 5.4 场景发布机制 (One-click Publish)
1.  **快照生成**: Editor 将当前的 `Project` 聚合根及其关联实体序列化为 `metadata.json`（工程元数据）与 `project.surrealdb`（配置库）。
2.  **资源打包**: 将关联的 SVG、脚本、图片资源打包至工程包（单文件或复合容器）。
3.  **部署**: 
    *   **本地模式**: 将工程包写入 Runtime 的加载路径；`StorageConfig::Embedded` 使用 `project.surrealdb`。
    *   **服务模式**: `StorageConfig::Service` 由 Runtime 连接独立 SurrealDB 服务端点（HTTP/WebSocket）。
4.  **热重载**: Runtime 接收到 `ReloadSignal`，在不停止整个进程的情况下重启采集任务和 UI 上下文。

### 5.5 存储初始化与同步流程
1.  读取 `Project.StorageConfig`：
    - `Embedded { file_path }`：打开本地 SurrealDB 文件作为唯一后端。
    - `Service { endpoint, credentials }`：连接独立 SurrealDB 服务作为唯一后端。
2.  若为服务模式：
    - 从工程包内的 `project.surrealdb` 读取配置数据（设备、标签、视图、用户、报警等）。
    - 以幂等方式导入至服务端（保持主键/ID 与命名空间一致）。
    - 标记服务端为权威数据源；本地文件仅作为初始 seed，不再参与运行时写入。
3.  初始化 `HistoryRepository` 与 `AlarmRepository` 指向所选后端；`RealtimeDB` 可按需启用作为只读缓存层。

## 6. 可靠性设计

### 6.1 崩溃恢复
*   Runtime 采用 Supervisor 模式 (如使用 `tokio` 的任务树管理)。
*   单个驱动 Panic 不影响主进程，Supervisor 负责捕获并重启驱动任务。

### 6.2 断线重连
*   Driver 内部维护连接状态机：`Disconnected` -> `Connecting` -> `Connected` -> `Faulted`。
*   指数退避算法控制重连频率。

### 6.3 数据缓存
*   网络/数据库中断时，历史数据暂存至本地磁盘 (文件队列/嵌入式库)。
*   恢复后自动通过后台任务续传至 SurrealDB。

### 6.4 系统日志
*   使用 `tracing` crate。
*   日志分级：`ERROR`, `WARN`, `INFO`, `DEBUG`, `TRACE`。
*   结构化字段：`{ device_id="plc-01", tag="temp", error="timeout" }`。

## 7. 接口设计 (External API)

> 注：Runtime 提供专用的数据交换接口，不提供通用的系统配置 REST API。

### 7.1 HTTP 数据接口 (Data API)
用于第三方系统（如 MES、ERP）获取实时数据或历史数据。

*   **协议**: HTTP/1.1 (RESTful JSON)
*   **鉴权**: Bearer Token (需关联具备相应权限的 User)

#### 7.1.1 接口定义
*   `GET /api/v1/data/tags/{tag_alias}`: 获取单点实时值。
*   `POST /api/v1/data/tags/{tag_alias}`: 写值 (需 Engineer/Admin 权限)。
    *   Body: `{"value": 123}`
*   `POST /api/v1/data/query`: 批量查询实时值。
*   `GET /api/v1/history/query`: 历史趋势查询 (透传查询 SurrealDB)。

### 7.2 编辑器-运行时交互接口 (Internal)
Editor 与 Runtime 之间的私有通信协议，用于工程发布与控制。

*   **机制**: IPC (Named Pipe / Unix Socket) 或 本地 TCP。
*   **功能**:
    *   `RELOAD`: 通知 Runtime 加载新工程。
    *   `STATUS`: 获取 Runtime 健康状态。
    *   `AUTH_POLICY`: 查询当前工程的认证策略用于前端流程控制。

## 8. UI 流程（技术视角）

**Editor**：启动 → Dashboard（最近工程） → 打开/新建 → 项目编辑器（设备、标签、画布、属性、报警、用户与权限） → 发布。
**Runtime**：启动 → Dashboard（最近工程/打开新工程） → 加载工程包 → 登录（若 `AuthPolicy.require_login`）或自动登录（若配置） → 监控主界面 → 设置/日志/用户切换。

> UI 模块绑定：Slint 组件与应用层 ViewModel 绑定，事件经由应用服务触发对领域模型的变更，持久化通过仓储接口落地至 SurrealDB（文件或服务）。

### 7.3 插件扩展接口 (Rust Trait)
支持开发者编写动态库 (.dll/.so) 扩展驱动或逻辑。

```rust
pub trait ExtensionPlugin: Send + Sync {
    fn on_load(&self, ctx: &mut PluginContext);
    fn on_unload(&self);
}
```
