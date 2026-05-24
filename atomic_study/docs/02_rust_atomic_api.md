# 02 Rust 原子 API 地图

当前问题型别：实现问题。

当前层：求解与实现层。

## 这一层在解决什么问题

这一层回答：

> Rust 把原子操作具体做成了哪些类型和方法？

## 当前已经掌握了什么

已经掌握：

```text
读      -> load
写      -> store
读-改-写 -> fetch_add / swap / compare_exchange 等
```

还掌握：

> `Ordering` 不是原子程度，而是内存操作之间的顺序约束。

## 接下来要补哪座桥

要补的桥：

```text
结构层对象
  ↓
Rust 标准库类型和方法
```

为什么必须补：

> 只有把抽象对象映射到 API，才能开始写正确代码。

## Rust 原子类型

### 原子布尔

```rust
std::sync::atomic::AtomicBool
```

用于：

```text
停止标志
一次性开关
状态位
```

### 原子整数

常见类型：

```rust
AtomicUsize
AtomicIsize
AtomicU8
AtomicU16
AtomicU32
AtomicU64
AtomicI8
AtomicI16
AtomicI32
AtomicI64
```

用于：

```text
计数器
状态机编号
版本号
索引
统计量
```

### 原子指针

```rust
AtomicPtr<T>
```

用于：

```text
无锁数据结构
底层内存管理
高级并发库内部
```

初学阶段只需要知道它存在，不建议过早手写。

## 方法地图

### `load`

结构层含义：

```text
原子读
```

代码形态：

```rust
let value = atomic_value.load(Ordering::Relaxed);
```

变量对应：

```text
atomic_value -> 原子变量
value        -> 本次读到的值
Ordering     -> 本次读操作的内存顺序约束
```

### `store`

结构层含义：

```text
原子写
```

代码形态：

```rust
atomic_value.store(new_value, Ordering::Relaxed);
```

变量对应：

```text
atomic_value -> 原子变量
new_value    -> 要写入的新值
Ordering     -> 本次写操作的内存顺序约束
```

### `fetch_add`

结构层含义：

```text
原子读-改-写
```

代码形态：

```rust
let old = counter.fetch_add(1, Ordering::Relaxed);
```

变量对应：

```text
counter -> 原子计数器
1       -> 增量
old     -> 加之前的旧值
```

注意：

> `fetch_add` 返回旧值，不是新值。

如果需要新值：

```rust
let new = counter.fetch_add(1, Ordering::Relaxed) + 1;
```

### `swap`

结构层含义：

```text
原子地把旧值换成新值，并返回旧值
```

代码形态：

```rust
let old = state.swap(new_state, Ordering::AcqRel);
```

适合：

```text
状态切换
取走一个标志
把某个槽位设置成新状态
```

### `compare_exchange`

结构层含义：

```text
如果当前值等于 expected，就把它改成 new。
否则不修改，并告诉你实际看到的值。
```

代码形态：

```rust
match value.compare_exchange(
    expected,
    new,
    Ordering::AcqRel,
    Ordering::Acquire,
) {
    Ok(old) => {
        // 成功：old == expected
    }
    Err(actual) => {
        // 失败：actual 是当前看到的值
    }
}
```

为什么有两个 `Ordering`：

```text
成功 Ordering：
比较成功且写入发生时使用。

失败 Ordering：
只读取到当前值、没有写入发生时使用。
```

失败 Ordering 不能是 `Release` 或 `AcqRel`，因为失败路径没有写入，无法释放任何东西。

## 抽象到具体

抽象结构：

```text
一个线程想更新共享计数器
```

具体代码：

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

let counter = AtomicUsize::new(0);
counter.fetch_add(1, Ordering::Relaxed);
```

映射：

```text
counter
  -> 共享内存位置的原子封装

fetch_add
  -> 原子读-改-写事件

Ordering::Relaxed
  -> 只要求 counter 自己的原子性和修改顺序，不发布其他数据
```

## 最容易用错的地方

1. 把 `Ordering` 当成“原子程度”。
2. 以为 `fetch_add` 返回新值。
3. 以为 `AtomicBool` 自动保护旁边的普通数据。
4. 用多个原子变量维护复杂不变量，却没有设计清楚它们之间的关系。
5. 为了避免 `Mutex`，过早手写无锁结构。

## 回收到总图

Rust API 和五层结构的对应：

```text
对象层：
AtomicBool / AtomicUsize

结构层：
load / store / fetch_add / compare_exchange

建模层：
Ordering

实现层：
编译器指令选择、CPU 原子指令、fence、缓存一致性
```

## 小检查

1. `fetch_add` 返回旧值还是新值？
2. `compare_exchange` 为什么需要成功和失败两个 Ordering？
3. `AtomicBool` 能否自动保护另一个普通变量？
4. `load`、`store`、`fetch_add` 分别对应结构层的哪三类访问？

