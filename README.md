# NeuroComplete

一个基于 Rust + egui 的教育向可视化神经网络搭建与游玩项目。玩家可在沙盒编辑器中通过拖拽节点构建网络原型，并在后续版本中导出或执行后端（Python + PyTorch）进行训练/推理。项目坚持 0 warn / 0 error、模块化与可本地化的工程实践。

## 核心特性
- 可视化节点图编辑：画布缩放/平移、节点选择与拖动、连线、框选等基础交互
- 节点面板重构：以“可拖拽小卡片”的方式展示节点，支持点击添加与拖拽到画布
- 拖拽预览层：将节点拖入画布时，显示半透明预览（跟随缩放比例，基于中心对齐）
- 节点系统（Node System）：
  - JSON 定义节点（inputs/outputs/components/category）
  - 程序化节点生成器（NodeGenerator），支持模板、批量/系列生成等
  - 管理器（NodeManager）按分类加载、管理、（预留）解锁机制
- 本地化：UI 字符串集中存放于 assets/strings.json，便于翻译与切换
- 工程规范：保持仓库整洁、零无谓告警，易维护与扩展

## 目录结构
```
NeuroComplete/
├─ neuro_complete/                # Rust 主工程（egui 桌面端）
│  ├─ assets/                     # 资源与本地化字符串（strings.json）
│  ├─ src/
│  │  ├─ sandbox_editor/         # 沙盒编辑器（画布、节点、拖拽等）
│  │  ├─ node_system/            # 节点系统（加载、生成器、模型定义）
│  │  ├─ main.rs                 # App 入口与菜单、状态管理
│  │  ├─ menu.rs                 # 主菜单界面
│  │  ├─ fog_shader.rs           # 着色器演示/工具
│  │  └─ ...
│  ├─ Cargo.toml
│  └─ README.md                  # 工程子文档（已有）
│
├─ 元件设计/                      # 文档：各类元件设计说明（中文）
├─ 关卡设计/                      # 文档：关卡/章节设计（中文）
└─ 原件JSON实现/                  # 各类元件的 JSON 实现（与节点系统对接）
```

## 运行与开发
- 环境要求：
  - Rust 稳定版（已使用 2024 edition）
  - Windows（当前工程包含少量 winapi 依赖；其他平台需稍作适配）
- 启动：
  1) 进入 `neuro_complete` 目录
  2) 执行：`cargo run`
- 依赖（见 Cargo.toml）：eframe/egui_glow/glow、serde/serde_json、winapi、egui_tabs 等

## 本地化（Localization）
- 所有 UI 文本全部集中在 `neuro_complete/assets/strings.json`
- 开发时请仅在代码中引用 key，不直接写死字符串，便于翻译与切换语言
- UI 展示默认使用英文（字体与跨平台渲染更稳定）；工程文档可使用中文

## 节点系统与沙盒编辑器概览
- NodeDefinition：定义节点名、输入/输出端口、组件集合
- NodeCategory：基础/常用/高级/IO 分类管理
- NodeManager：
  - 从 JSON 目录加载并按分类整理
  - unlocked/unlocked_nodes 机制预留（用于关卡解锁）
  - 集成 NodeGenerator 以支持程序化生成
- NodeGenerator：
  - 模板化生成、批量/系列生成（提供常见层/激活/损失等）
  - 自定义节点生成 UI（node_generator_ui.rs）
- 沙盒编辑器（AdvancedNodeGraph）：
  - 画布坐标与屏幕坐标转换（支持缩放、平移）
  - 节点渲染基于中心点缩放，拖拽预览层与其保持一致
  - 节点/连线/选择框的绘制顺序层次清晰

## 设计与实践
- 代码风格：模块化、可扩展，遵循现有工程的模式与命名
- 性能与体验：
  - 节点绘制与交互在 egui 帧内完成
  - 拖拽预览与节点实际绘制的语义完全一致（中心对齐 + 缩放）
- 安全与规范：
  - 禁止提交任何敏感信息（如密钥）
  - 保持 0 warn / 0 error（对于不可避免或无意义的警告使用 #[allow] 精准抑制）

## 路线图（Roadmap）
- [ ] 节点到后端（Python + PyTorch）导出/运行
- [ ] 关卡系统与节点解锁/奖励机制
- [ ] 节点类型与端口的更丰富校验与提示
- [ ] 项目保存/加载与分享
- [ ] 多语言切换与字体资源优化

## 贡献与许可证
- 欢迎 Issue/PR，一起完善功能与体验
- 许可证：将在后续补充（默认以开源友好协议为目标）
