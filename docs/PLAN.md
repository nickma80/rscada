# RScada 开发计划 (Development Plan)

本文档根据 **PRD v2.0** 和 **Technical Design** (DDD 架构) 编写，指导 RScada 系统的分阶段开发。

## 阶段一：核心架构与基础设施 (Phase 1: Foundation)

**目标**：搭建 Rust Workspace，实现核心领域模型与数据存储层，打通"数据定义-存储"链路。

### 1.1 项目初始化
- [x] **Workspace 搭建**：
    - 创建 `Cargo.toml` (Workspace)。
    - 初始化 crate：`rscada-core` (Shared Kernel), `rscada-editor` (App), `rscada-runtime` (App), `rscada-drivers` (Infra).
- [x] **依赖管理**：引入 `tokio`, `surrealdb`, `serde`, `slint`, `tracing`, `uuid` 等核心库。

### 1.2 领域层实现 (rscada-core)
- [x] **配置上下文 (Configuration)**：
    - 定义 `Project` (Aggregate Root), `Device`, `Tag` 实体。
    - 实现 `ProtocolConfig` 值对象 (Modbus 等)。
- [x] **采集上下文 (Acquisition)**：
    - 定义 `TagValue`, `Quality` 值对象。
    - 定义 `Driver` Trait (异步接口)。
- [ ] **领域模型完善 (DDD)**：
    - [ ] 新增 `AuthPolicy` (认证策略) 与 `StorageConfig` (存储配置) 值对象。
    - [ ] 定义 `View` (画面) 与 `AlarmRule` (报警规则) 实体。

### 1.3 基础设施层实现
- [x] **SurrealDB 集成**：
    - 实现 `DatabaseClient` 基础封装。
- [x] **日志系统**：
    - 配置 `tracing-subscriber`，实现控制台日志输出。
- [x] **驱动层原型 (rscada-drivers)**：
    - Modbus TCP 驱动实现 (`connect`, `read_tags`)。

---

## 阶段二：MVP 原型与闭环 (Phase 2: MVP Prototype)

**目标**：实现 Editor 基础组态与 Runtime 核心采集，打通"编辑-发布-运行"闭环。

### 2.1 Editor 基础功能 (rscada-editor)
- [x] **UI 框架搭建**：
    - Slint 主窗口布局 (侧边栏、画布、属性栏)。
- [x] **工程管理**：
    - 新建/打开/保存工程 (JSON/SurrealDB)。
- [x] **设备/标签管理**：
    - 设备增删改查 UI。
    - 标签列表编辑 UI。

### 2.2 Runtime 核心引擎 (rscada-runtime)
- [x] **引擎基础**：
    - `RuntimeEngine` 结构体与生命周期管理。
    - 驱动自动实例化与连接 (`init_drivers`)。
    - 采集循环 (`start` loop)。
- [x] **数据持久化 (初步)**：
    - 采集数据写入 SurrealDB (`history` 表)。

### 2.3 存储与发布机制 (Storage & Publishing)
- [x] **存储适配器 (Storage Adapter)**：
    - 实现 `EmbeddedSurrealAdapter` (本地文件模式) - 集成在 DatabaseClient。
    - 实现 `ServiceSurrealAdapter` (独立服务模式) - 集成在 DatabaseClient。
    - Runtime 启动时根据 `StorageConfig` 选择唯一后端。
- [x] **发布流程 (Editor)**：
    - 实现"发布"功能：生成工程包。
    - 产物包含：`metadata.json` (元数据) + `project.surrealdb` (配置库)。
- [x] **加载流程 (Runtime)**：
    - 解析工程包元数据。
    - **服务模式同步**：启动时将 `project.surrealdb` 配置数据同步至独立 Server。

### 2.4 编辑-运行闭环
- [x] **进程联动**：
    - Editor 调用 Runtime 子进程加载发布包。
- [x] **Runtime 基础 UI**：
    - 显示当前工程信息与设备在线状态。
    - 简单的实时数据列表 (用于调试)。

---

## 阶段三：安全与连接性 (Phase 3: Security & Connectivity)

**目标**：实现运行时登录认证、多角色权限控制及更丰富的连接能力。

### 3.1 身份认证 (Runtime)
- [x] **认证服务 (AuthService)**：
    - 实现 `login` (基于 `user` 表)。
    - 处理 `AuthPolicy`：判断是否需要登录/自动登录。
- [x] **登录 UI**：
    - Runtime 启动/加载工程后的登录弹窗。
- [x] **角色权限 (RBAC)**：
    - 实现 Operator, Engineer, Admin, Supervisor 四种角色。
    - 权限检查拦截器。

### 3.2 高级连接性
- [ ] **MQTT 驱动**：支持发布/订阅模式。
- [ ] **S7 驱动**：西门子 PLC 支持。
- [ ] **数据同步优化**：
    - 优化服务模式下的配置同步逻辑 (Diff/幂等写入)。

---

## 阶段四：图形化组态与监控 (Phase 4: Visual Configuration)

**目标**：实现所见即所得的画面编辑与高性能渲染。

### 4.1 画面编辑器 (Editor)
- [x] **组件库**：基础控件 (文本, 按钮) 与工业控件 (仪表, 管道)。
- [x] **画布交互**：拖拽、缩放、对齐、图层。
- [x] **属性绑定**：
    - 将组件属性 (颜色, 值, 角度) 绑定至 Tag。

### 4.2 运行时渲染 (Runtime)
- [x] **视图加载器**：解析 `View` 定义构建 UI 树。
- [x] **动态更新**：
    - 基于 `RealtimeDB` (缓存) 的高频 UI 刷新。
    - 动画系统实现。

---

## 阶段五：业务深度与生态 (Phase 5: Business & Ecosystem)

**目标**：完善报警、历史分析、对外接口及系统可靠性。

### 5.1 报警与历史
- [ ] **报警引擎**：
    - 实时阈值检测与状态流转 (Active/Ack/Cleared)。
    - 报警记录持久化。
- [ ] **趋势分析 UI**：
    - 历史曲线控件 (查询 SurrealDB `history` 表)。

### 5.2 外部接口 (API)
- [ ] **HTTP Data API**：提供 RESTful 读写接口。
- [ ] **Editor-Runtime IPC**：
    - 状态查询、重载信号、日志流回传。

### 5.3 可靠性与分发
- [ ] **断线重连**：驱动层指数退避重连。
- [ ] **缓存续传**：网络中断时的本地文件队列缓存。
- [ ] **CI/CD**：跨平台构建流水线。
