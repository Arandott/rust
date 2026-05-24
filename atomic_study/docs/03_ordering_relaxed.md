# 03 `Relaxed`：只管原子变量自己

当前问题型别：建模问题。

当前层：建模层。

## 这一层在解决什么问题

这一层回答：

> `Ordering::Relaxed` 到底保证什么，又不保证什么？

## 当前已经掌握了什么

已经掌握：

```text
原子性：
某个原子变量自己的访问完整、合法、不可分割。

可见性顺序：
一个原子操作能否把周围的普通读写一起排序给其他线程看。
```

## 接下来要补哪座桥

要补的桥：

```text
原子操作自身合法
  不等于
跨变量发布数据
```

为什么必须补：

> `Relaxed` 很常用，但它也是最容易被误解的 Ordering。

## 定义

`Relaxed` 的直觉定义：

> 只保证这个原子变量自己的操作是原子的，不建立这个操作和其他内存操作之间的同步关系。

更精确地说：

```text
Relaxed load/store/RMW
  保证：
  - 对该原子变量的访问是原子的
  - 不产生普通数据竞争
  - 同一个原子变量有一致的修改顺序

  不保证：
  - 这个原子操作之前的普通写会被另一个线程看见
  - 这个原子操作之后的普通读写不会被重排
  - 多个原子变量之间形成一个简单全局顺序
```

## 新对象：修改顺序

类别：建模对象。

所属层：建模层。

定义：

> 对每一个原子变量，所有修改它的操作都会形成某个单独的顺序。这个顺序叫该原子变量的修改顺序。

为什么此刻必须出现：

> 它解释了为什么 `Relaxed` 计数器仍然不会丢失更新。

和已有对象的关系：

> `fetch_add` 是修改原子变量的 RMW 操作，它会进入这个变量自己的修改顺序。

对象类别：

> 建模对象。

## 抽象解释

假设：

```text
counter = AtomicUsize(0)
```

多个线程执行：

```text
counter.fetch_add(1, Relaxed)
```

即使用 `Relaxed`，每次 `fetch_add` 仍然必须进入 `counter` 自己的修改顺序：

```text
0 -> 1 -> 2 -> 3 -> ...
```

所以独立计数器可以用 `Relaxed`。

但如果是：

```text
data = 42
ready.store(true, Relaxed)
```

另一个线程：

```text
if ready.load(Relaxed) {
    read data
}
```

`Relaxed` 不建立：

```text
看到 ready == true
=> 一定看到 data = 42
```

这座桥需要 `Release` / `Acquire`。

## 最小具体例子 1：独立计数器

抽象：

```text
只关心 counter 自己最后是多少。
counter 不发布其他数据。
```

代码：

```rust
counter.fetch_add(1, Ordering::Relaxed);
```

为什么可以：

```text
每次加一都进入 counter 的修改顺序。
没有其他普通数据依赖 counter 的值来发布。
```

## 最小具体例子 2：停止标志

抽象：

```text
只关心 stop 自己是否从 false 变成 true。
看到 stop == true 后，不需要读取另一个由它发布的数据结构。
```

代码：

```rust
while !stop.load(Ordering::Relaxed) {
    work();
}

stop.store(true, Ordering::Relaxed);
```

为什么通常可以：

```text
stop 只是停止信号。
它不携带“别的数据已经准备好”的含义。
```

## 反例：用 Relaxed 发布数据

不推荐的结构：

```text
线程 A：
data = 42
ready.store(true, Relaxed)

线程 B：
if ready.load(Relaxed) {
    print(data)
}
```

问题：

```text
Relaxed 只保证 ready 自己。
它不保证 data 的写入在 B 看到 ready 后也可见。
```

## 体系结构直觉

`Relaxed` 通常允许硬件保留很多自由：

```text
store buffer 可以缓冲写入
load 可以从本地缓存读取
不同地址的操作不必形成强全局顺序
```

因此 `Relaxed` 成本低，但表达力也弱。

## 回收到总图

`Relaxed` 的位置：

```text
对象层：
原子变量存在。

结构层：
load/store/RMW 是原子的。

建模层：
只给单个原子变量自己的修改顺序，不建立跨变量同步。

实现层：
通常可以映射到较轻量的硬件原子操作。
```

## 小检查

1. `Relaxed` 是否保证 `fetch_add` 不丢失更新？
2. `Relaxed` 是否保证看到 `ready == true` 后一定看到普通 `data`？
3. 独立计数器为什么适合 `Relaxed`？
4. 停止标志什么时候可以用 `Relaxed`，什么时候不能只用 `Relaxed`？

