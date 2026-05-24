# 04 `Release` / `Acquire`：发布与获取

当前问题型别：建模问题 + 实现问题。

当前层：建模层。

## 这一层在解决什么问题

这一层回答：

> 怎样让 `ready == true` 成为“data 已经准备好”的可靠信号？

## 当前已经掌握了什么

已经掌握：

```text
Relaxed：
只保证原子变量自己，不发布其他数据。

ready/data 问题：
ready 是原子的，不自动推出 data 对另一个线程可见。
```

## 接下来要补哪座桥

要补的桥：

```text
线程 A 写普通 data
  ↓
线程 A Release 写 ready
  ↓
线程 B Acquire 读 ready
  ↓
线程 B 安全地读取 data
```

为什么必须补：

> 这是原子操作最重要的实际模式之一：发布-获取。

## 定义：Release

`Release` 的直觉定义：

> 在这个原子写之前的普通写，不能被发布到这个原子写之后；当另一个线程用匹配的 `Acquire` 看到这个写入时，它也能看到此前被发布的内容。

用于：

```text
发布数据
释放资源
把“我已经写好了”告诉别人
```

## 定义：Acquire

`Acquire` 的直觉定义：

> 当这个原子读读到了某个 `Release` 写入的值时，读线程获得该写入之前发布的内容；并且后续读写不能被移到这个 Acquire 之前。

用于：

```text
获取数据
进入临界状态
看到 ready 后读取被发布的内容
```

## 定义：同步关系

类别：建模对象。

所属层：建模层。

定义：

> 如果线程 B 的 `Acquire` 读到了线程 A 的 `Release` 写入产生的值，那么这两个原子操作之间建立同步关系。

为什么此刻必须出现：

> 它是从“看到 ready”推到“看到 data”的中间桥梁。

和已有对象的关系：

> `Release` 是发布端，`Acquire` 是获取端，同步关系把两个线程连接起来。

对象类别：

> 建模对象。

## 抽象解释

发布端：

```text
线程 A：
1. 写 data
2. ready.store(true, Release)
```

获取端：

```text
线程 B：
1. 等到 ready.load(Acquire) == true
2. 读 data
```

推理链：

```text
B 的 Acquire load 读到了 A 的 Release store 写入的 true
=> A 的 Release 与 B 的 Acquire 建立同步关系
=> A 在 Release 之前的写入，对 B 在 Acquire 之后的读取可见
=> B 可以看到 data = 42
```

这里每一步都是建模层规则，不是经验猜测。

## 最小具体例子

理论对象：

```text
data  -> 被发布的数据
ready -> 发布标志
A     -> 生产者线程
B     -> 消费者线程
```

代码骨架：

```rust
// 线程 A
write_data();
ready.store(true, Ordering::Release);

// 线程 B
while !ready.load(Ordering::Acquire) {
    std::hint::spin_loop();
}
read_data();
```

变量映射：

```text
write_data()
  -> 普通数据写入

ready.store(true, Release)
  -> 发布事件

ready.load(Acquire)
  -> 获取事件

read_data()
  -> 依赖发布结果的普通数据读取
```

## 为什么不是两个方向都用 SeqCst

`SeqCst` 当然也能表达这个同步，但它更强。

`Release` / `Acquire` 常用的原因：

```text
它刚好表达发布-获取关系
比 SeqCst 给硬件和编译器更多自由
在弱内存架构上可能减少成本
```

这不是唯一选择，而是常见建模选择。

## 体系结构直觉

可以把 `Release` 想成：

```text
在发布 ready 之前，先把前面的写入安排好，不让它们跨到 ready 之后。
```

可以把 `Acquire` 想成：

```text
看到 ready 后，再读取 ready 后面的数据；不要让后续读取跑到 ready 之前。
```

在不同 CPU 上，编译器可能生成不同指令：

```text
x86：
很多 Acquire/Release 情况下天然较强，额外 fence 可能较少。

ARM/RISC-V：
可能需要专门的 acquire/release 指令或 fence。
```

语言层规则相同，实现层策略不同。

## 最容易错的地方

1. 只有 `Release` 没有 `Acquire`，同步关系不完整。
2. 只有 `Acquire` 但读到的值不是来自对应 `Release`，不能推出发布内容。
3. 用 `Relaxed` 读 ready，然后读 data，不能完成发布-获取。
4. 把 `Release` 用在 load 上，或把 `Acquire` 用在纯 store 上，这是概念方向错位。

## 回收到总图

```text
原子性：
ready 自己读写完整。

Release/Acquire：
把 ready 和 data 之间的跨线程因果关系建起来。

体系结构：
通过限制重排、缓冲传播和读取顺序实现这种关系。
```

## 小检查

1. `Release` 通常用于发布端还是获取端？
2. `Acquire` 必须读到什么，才能和 `Release` 建立同步？
3. 为什么 `ready.store(true, Relaxed)` 不够？
4. 如果 `ready.load(Acquire)` 一直读到 `false`，是否已经获取了 `data`？

