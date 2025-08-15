# PythonIO脚本元件

### 作用
允许玩家在关卡或模块中编写自定义Python脚本，通过脚本灵活操控多个自己在程序里定义的输入或者输出的IO引脚，实现复杂的数据输入输出逻辑和自动化操作。

### 输入
- 脚本内容：玩家自定义的Python代码
- IO引脚配置：输入输出引脚数量、类型、命名
- 参数设置：脚本执行周期、触发条件

### 输出
- IO信号：脚本控制下的输入输出数据
- 执行结果：脚本运行状态、调试信息

### 效果
玩家可通过Python脚本实现自定义数据流、信号处理、自动化控制等高级功能，极大提升关卡和模块的扩展性与可玩性。

Python IO功能需要开发一个python库或者什么的东西，总之需要以下功能：
    1.定义输入输出引脚：
        Input <input_type> <input_pin_name>
        Output <output_type> <output_pin_name>
    2.引脚操作，例：
        Output FloatArray3 MyArray
        for i in range (i , 100)
            MyArray = [i , i , i]
            MyArray.Output()
    3.引脚读取，例：
        Input FloatArray3 MyArray
        Number = MyArray.Input()
    4.更多功能欢迎补充