# libdifftastic

基于 [difftastic](https://github.com/Wilfred/difftastic) **0.72.0** 裁剪出的语法感知 diff 库，面向版本控制系统的 diff 分析后端。

本仓库保留 difftastic 的语法树解析、结构 diff、行级回退和语法高亮分类，移除了命令行、终端渲染、目录遍历、冲突标记解析、gitattributes 处理和文档站点等内容。

## 能力

- 使用 tree-sitter 解析源代码，按语法结构比较内容，而不是逐行比较。
- 返回变更 token 的位置和类型（整 token、字符串/注释中的词、变更项上下文）。
- 返回按配置合并的 hunk 和对齐后的行号。
- 支持语言自动检测、显式语言/纯文本覆盖。
- 支持 `ignore_comments`、`strip_cr`、字节上限、解析错误上限和图规模上限。
- 支持二进制内容检测；二进制结果只报告字节变化。
- 不支持的语言或解析失败时，自动回退到行级 + 词级 diff。

## 作为依赖使用

```toml
[dependencies]
libdifftastic = { path = "../libdifftastic" }
```

```rust
use std::path::Path;
use libdifftastic::{diff_text, DiffOptions};

let old = "fn main() { let value = 1; }\n";
let new = "fn main() { let value = 2; }\n";

let diff = diff_text(
    Path::new("src/main.rs"),
    old,
    new,
    &DiffOptions::default(),
);

assert!(diff.has_changes());
for token in &diff.new_tokens {
    println!(
        "new token at {}:{}..{} ({:?}, {:?})",
        token.line, token.start_col, token.end_col, token.kind, token.highlight
    );
}
```

更多入口：

- `diff_text(path, old_src, new_src, options)`：已经解码的文本。
- `diff_bytes(path, old_bytes, new_bytes, options)`：原始字节，自动识别文本/二进制。
- `diff_files(old_path, new_path, options)`：读取两个文件并分析，使用新文件路径检测语言。

完整示例见 [`examples/diff_text.rs`](examples/diff_text.rs)。

## 结果约定

- `line`、`start_col`、`end_col` 都是 **0 起始**；`start_col` / `end_col` 是行内字节偏移。
- 文本在分析前会进行 CR 归一化（默认开启）和末尾换行归一化，token 位置对应归一化后的文本。
- `old_tokens` 表示旧文件中的删除/词变更，`new_tokens` 表示新文件中的新增/词变更。
- `DiffHunk::aligned_lines` 包含 `context_lines` 配置的上下文行；`old_novel_lines` / `new_novel_lines` 只包含发生变化的行。
- `format` 为 `PlainText` 或 `TextFallback` 时，说明使用了行级回退；`TextFallback::reason` 给出原因。
- `has_changes()` 对二进制按字节比较，对文本按结构 diff 结果判断。

## 配置

`DiffOptions` 默认值与 difftastic CLI 的安全默认值一致：

| 字段 | 默认值 | 作用 |
| --- | --- | --- |
| `graph_limit` | 3,000,000 | 内部 diff 图顶点上限，超出后回退到行级 diff |
| `byte_limit` | 1,000,000 | 单侧输入字节上限，超出后回退到行级 diff |
| `parse_error_limit` | 0 | 容忍的 tree-sitter 解析错误数 |
| `ignore_comments` | `false` | 比较时忽略注释 |
| `strip_cr` | `true` | 比较前删除 `\r` |
| `context_lines` | 3 | hunk 周围保留的未变更行数 |
| `language_override` | `None` | 强制指定 `Language` 或 `PlainText` |

## 裁剪说明

已移除：

- `difft` 可执行文件和 `clap` 参数解析；
- 终端 side-by-side / inline / JSON 渲染及终端宽度/颜色处理；
- 目录遍历、目录对比、冲突标记解析、`.gitattributes` 判断；
- 打包配置、文档站点、翻译、截图、示例静态资源和演示/样本文件。

保留：

- `src/parse/`、`src/diff/`、`src/line_parser.rs` 等分析核心；
- 全部 tree-sitter 语言解析器和 vendored 解析器；
- 必要的 MIT 许可证、AI policy 和原始 CHANGELOG。

## 构建与测试

```bash
cargo test
cargo check --lib
cargo run --example diff_text
```

本库的 MSRV 保留为 Rust 1.85.0，但仓库不再强制固定工具链。

## 上游与许可

- Upstream: <https://github.com/Wilfred/difftastic>
- 选定稳定版本: `0.72.0`（提交 `6201bc988aba1f5fc49cd0799461fba2aed5e0cf`）
- 许可证: MIT，见 [`LICENSE`](LICENSE)
