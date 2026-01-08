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
    - [ ] 可视化上下文新增：`SvgSymbol`（实体）、`SvgProperty`（值对象）、`SvgBinding`（值对象）、`SvgAnimation`（实体）、`SvgScriptPolicy`（值对象）、`SvgEvent`（值对象），并与 `Widget/View/Project` 聚合关系对齐（参考 PRD 2.6）。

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
    - 实现发布功能并集成完整性校验（死链检查、脚本语法验证）。
    - 支持两种发布模式：`Local JSON`（生成 `project.rscada.json`）与 `Config Server`（推送校验后的配置至 SurrealDB）。
    - 是否生成 SurrealDB 文件数据库由 Runtime 根据配置的存储策略决定。
- [x] **加载流程 (Runtime)**：
    - 本地文件模式：解析 `project.rscada.json` 并构建内存模型。
    - 配置服务模式：启动时从 SurrealDB 拉取最新配置（含重试与缓存策略）。

### 2.4 编辑-运行闭环
- [x] **进程联动**：
    - Editor 调用 Runtime 子进程加载发布包。
- [x] **Runtime 基础 UI**：
    - 显示当前工程信息与设备在线状态。
    - 简单的实时数据列表 (用于调试)。

### 2.5 国际化 (I18n) 基础支持 (Editor & Runtime)
**目标**：提供中英双语切换能力，外部化文本资源，统一格式化与术语治理。
- [ ] **领域与服务**：实现 `I18nService`、`Locale`、`ResourceBundle` 值对象与服务接口（键查找、占位符替换、数字/日期格式化、回退策略）。
- [ ] **语言包组织**：按模块前缀维护键空间（如 `page.devices.title`、`menu.file.open`），拆分 `editor/runtime/common` 语言包文件。
- [ ] **编辑器集成**：在 `MenuBar/StatusBar` 提供语言切换入口；即时刷新当前页面；持久化用户语言偏好。
- [ ] **运行时集成**：从 `SystemConfig.locale` 初始化语言；登录选择可覆盖；记录缺失键日志。
- [ ] **页面覆盖（首批）**：`WelcomePage`、`ProjectDashboard`、`DevicesPage`、`TagsPage`、`ViewsPage`、`AlarmPage`、`UsersPage`、`StatusBar`、`MenuBar` 文案外部化。
- [ ] **构建治理**：添加构建期扫描，检测硬编码字符串与语言包缺失键并告警。
- [ ] **测试**：单元测试（查找/占位符/回退/格式化）、快照测试（多语言页面比对）。
- [ ] **交付物**：语言包文件（`zh-CN`、`en-US`）、服务实现与接入、文案清单与缺失键报告、验收用例通过。

---

## 阶段三：安全、连接与合规 (Phase 3: Security, Connectivity & Compliance)

**目标**：实现运行时登录认证、FDA 合规审计及更丰富的工业连接能力。

### 3.1 身份认证 (Runtime)
- [x] **认证服务 (AuthService)**：
    - 实现 `login` (基于 `user` 表)。
    - 处理 `AuthPolicy`：判断是否需要登录/自动登录。
- [x] **登录 UI**：
    - Runtime 启动/加载工程后的登录弹窗。
- [x] **角色权限 (RBAC)**：
    - 实现 Operator, Engineer, Admin, Supervisor 四种角色。
    - 权限检查拦截器。

### 3.2 合规性 (Compliance) - FDA 21 CFR Part 11
- [ ] **审计追踪 (Audit Trail)**：
    - 记录关键操作 (登录, 写值, 报警确认, 配方修改)。
    - 记录结构：`Who`, `When`, `Where`, `Old Value`, `New Value`, `Reason`, `Checksum`。
- [ ] **电子签名**：
    - 关键操作强制二次密码验证。
- [ ] **防篡改导出**：
    - 审计日志导出为 PDF/CSV。

### 3.3 高级连接性 (Advanced Connectivity)
- [ ] **MQTT 驱动**：支持发布/订阅模式 (Sparkplug B)。
- [ ] **S7 驱动**：西门子 S7-300/1200/1500 (ISO-on-TCP)。
- [ ] **ODBC/SQL Bridge**：连接 MySQL/SQL Server 进行数据交换。
- [ ] **其他工业协议**：
    - [ ] Beckhoff ADS
    - [ ] Ethernet/IP (Logix)
    - [ ] BACnet/IP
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
- [ ] **SVG 属性支持**：
    - 支持核心元素与属性（`rect/circle/ellipse/path/line/polyline/polygon/g/text/image/symbol/use/defs`；`id/class/x/y/cx/cy/r/rx/ry/d/width/height/viewBox/preserveAspectRatio/transform/fill/stroke/stroke-width/opacity/display/visibility/pointer-events/filter/clipPath/mask/style/data-*`）。
- [ ] **数据绑定与表达式**：
    - 将 SVG 属性映射为属性项并绑定至变量，支持线性/脚本映射、死区与节流。
- [ ] **事件与动作**：
    - 支持点击/按下/释放/悬停等事件，触发置位、画面跳转、弹窗等动作。
- [ ] **脚本沙箱**：
    - 解析 `<script>` 与 `on*` 事件属性；编辑器语法与安全校验；运行时沙箱执行（白名单 API：读写 Tag、事件触发、定时器；禁用 `eval/Function/XMLHttpRequest` 与网络访问）。
- [ ] **资源管理**：
    - 自定义 SVG 导入分类与命名规范；外部资源本地化或 Data URI；资源去重与缓存优化。

### 4.2 运行时渲染 (Runtime)
- [x] **视图加载器**：解析 `View` 定义构建 UI 树。
- [x] **动态更新**：
    - 基于 `RealtimeDB` (缓存) 的高频 UI 刷新。
    - 动画系统实现。
- [ ] **SVG 动画引擎**：
    - 支持 SMIL `<animate>/<animateTransform>/<set>` 与 CSS 关键帧；变量绑定驱动；播放/暂停/恢复与时间线查询。
- [ ] **性能与体验**：
    - 工具箱大列表虚拟化；拖拽与渲染流畅；画布缩放手势平滑；`viewBox/preserveAspectRatio` 跨分辨率一致性。

---

## 阶段五：高级逻辑与业务生态 (Phase 5: Advanced Logic & Business)

**目标**：实现脚本引擎、计算标签、调度、报表配方等高级业务功能。

### 5.1 核心逻辑引擎
- [ ] **计算引擎 (Calculation Engine)**：
    - 实现 `Derived Tag` (计算标签) 实时计算。
- [ ] **调度引擎 (Scheduler Engine)**：
    - 基于 Cron 的定时任务调度。
- [ ] **脚本服务 (Scripting Host)**：
    - 集成脚本运行时：Rust (原生), Lua (轻量), Python (数据处理)。
    - 实现脚本 API 绑定：读写 Tag, 数据库访问, HTTP 请求。

### 5.2 业务模块
- [ ] **报警引擎**：
    - 实时阈值检测与状态流转 (Active/Ack/Cleared)。
    - 报警策略：搁置 (Shelving), 升级, 抑制。
    - 多通道通知：Email, Webhook, SMS。
- [ ] **配方管理 (Recipe)**：
    - 配方定义、版本管理、上传/下载。
- [ ] **报表系统 (Reporting)**：
    - 模板设计与 PDF/Excel 生成。

### 5.3 数据治理与分析
- [ ] **历史趋势分析 UI**：
    - 交互式趋势图控件。
- [ ] **数据生命周期**：
    - 数据保留策略 (Retention Policy) 实现。
    - 历史数据降采样 (Downsampling) 任务。
- [ ] **对外接口 (API)**：
    - RESTful Data API。

### 5.4 系统可靠性
- [ ] **断线重连**：驱动层指数退避重连。
- [ ] **缓存续传**：网络中断时的本地文件队列缓存。
