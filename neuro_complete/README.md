# NeuroComplete

## 开发思路与大致架构
NeuroComplete 是一款教育性游戏，玩家通过拖拽节点设计神经网络，编译成PyTorch代码运行。

- **前端**：Rust + Egui（eframe运行），处理UI和节点图。
- **后端**：Python + PyTorch，运行生成的神经网络。
- **模块化**：UI分离、本地化JSON、未来节点编译器独立。
- **本地化**：字符串存assets/strings.json，便于翻译。

## 菜单界面实现方案
- 用Egui CentralPanel显示按钮。
- 加载JSON解析字符串。
- 按钮：开始游戏（空）、沙盒模式（未来加载项目）、设置（空）、退出（关闭app）。

目标：0 warn/error，高效整洁。