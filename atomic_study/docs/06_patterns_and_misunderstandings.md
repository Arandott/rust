# 06 模式、取舍与常见误解

当前问题型别：关系问题 + 实现问题。

当前层：求解与实现层。

## 这一层在解决什么问题

这一层回答：

> 什么时候该用原子？什么时候该用 `Mutex`？哪些直觉容易错？

## 判断原则

### 适合原子的情况

通常适合原子：

```text
一个独立计数器
一个停止标志
一个状态位
一个版本号
一个简单状态机
一次性初始化标志
```

共同特点：

```text
共享状态很小
操作可以清晰表达成 load/store/RMW/CAS
不变量集中在一个原子变量上
```

### 适合 Mutex 的情况

通常适合 `Mutex`：

```text
多个字段必须一起保持一致
需要修改 Vec / HashMap / String 等复杂结构
需要等待条件
需要长一点的临界区
需要清楚表达“这段代码独占访问”
```

共同特点：

```text
不变量跨多个内存位置
操作不是简单的单变量原子更新
```

## 模式 1：独立计数器

结构：

```text
counter = AtomicUsize
```

写法：

```rust
counter.fetch_add(1, Ordering::Relaxed);
```

为什么 `Relaxed` 通常足够：

```text
只关心 counter 自己的最终值。
counter 不发布其他数据。
```

## 模式 2：停止标志

结构：

```text
stop = AtomicBool
```

写法：

```rust
while !stop.load(Ordering::Relaxed) {
    work();
}

stop.store(true, Ordering::Relaxed);
```

为什么 `Relaxed` 通常足够：

```text
只关心 stop 自己。
看到 true 后不需要读取被它发布的普通数据。
```

什么时候不够：

```text
如果 stop == true 同时意味着“某些普通数据已经写好”，就需要 Release/Acquire 或其他同步。
```

## 模式 3：发布数据

结构：

```text
data  = 普通数据
ready = AtomicBool
```

写法：

```rust
// 发布端
write_data();
ready.store(true, Ordering::Release);

// 获取端
while !ready.load(Ordering::Acquire) {
    std::hint::spin_loop();
}
read_data();
```

关键：

> 看到 `ready == true` 不是因为 ready 本身神奇，而是因为 `Release` 和 `Acquire` 建立了同步关系。

## 模式 4：多字段不变量

结构：

```text
items: Vec<usize>
sum: usize
```

不变量：

```text
sum == items.iter().sum()
```

如果多个线程都要同时维护这个不变量，通常用：

```rust
Mutex<Totals>
```

而不是把每个字段都硬拆成原子。

## 常见误解

### 误解 1：原子操作就是更快的锁

纠正：

> 原子操作和锁解决的问题重叠但不相同。锁保护一段临界区；原子操作保护某些单变量访问和特定同步关系。

### 误解 2：用了一个原子变量，旁边的数据也安全

纠正：

> 原子变量只自动保证自己。旁边的数据需要 Release/Acquire、锁或其他同步机制建立关系。

### 误解 3：`Relaxed` 什么都不保证

纠正：

> `Relaxed` 仍然保证原子变量自己的访问合法、完整，并有该变量自己的修改顺序。

### 误解 4：`SeqCst` 总是正确且最好

纠正：

> `SeqCst` 最容易推理，但不自动保护复杂不变量，也可能比需要的约束更强。

### 误解 5：编译器很坏

纠正：

> 更准确地说，编译器、CPU 和程序员之间需要同步契约。没有契约时，编译器只需要保住单线程语义，不需要猜测跨线程意图。

### 误解 6：体系结构不重要

纠正：

> 真正理解内存顺序必须理解现代体系结构。语言模型提供统一抽象，体系结构解释为什么这个抽象必要且有成本。

## 决策表

```text
问题：
只统计次数？
选择：
AtomicUsize + fetch_add(Relaxed)

问题：
只通知线程停止？
选择：
AtomicBool + load/store(Relaxed)

问题：
ready 表示 data 已写好？
选择：
Release store + Acquire load

问题：
多个字段必须同时一致？
选择：
Mutex

问题：
需要条件更新一个状态？
选择：
compare_exchange，必要时 CAS 循环

问题：
不知道该用什么 Ordering？
选择：
先用 Mutex 或 SeqCst 保守表达，再逐步证明能否放宽
```

## 回收到总图

原子不是为了炫技。它适合：

```text
小状态
清楚协议
明确 Ordering
能解释为什么不用锁
```

一旦解释不清楚：

> 优先使用 `Mutex`、channel 或更高层并发工具。

## 小检查

1. 为什么多字段不变量通常更适合 `Mutex`？
2. 独立计数器为什么适合 `Relaxed`？
3. `ready/data` 模式为什么不能只靠 `Relaxed`？
4. 你能否说出一个“原子不如锁清楚”的例子？

