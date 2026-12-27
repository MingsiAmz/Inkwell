# Inkwell 墨井

[ENGLISH](./README_EN.md)

轻量级静态网站生成器，将 Markdown 源文件渲染为 HTML 页面，支持 Frontmatter 元数据解析、多页面并发生成与插件式页面处理器。

## 特性

- **多子命令**：`build`、`new`、`version`、`default`，支持命令行参数解析与分发，并可通过 `default` 命令将输入输出目录持久化到 `config.cfg`
- **Markdown 解析**：基于 `pulldown-cmark`，支持标题、粗体、斜体、行内代码、链接、无序列表、段落、表格、删除线、任务列表
- **Frontmatter 元数据**：YAML 风格 `---` 分隔符，自动解析标题、作者等元信息
- **插件式页面处理器**：`PageProcessor` trait + `Box<dyn PageProcessor>` 动态分发，内置 `MarkdownProcessor`
- **并发生成**：`std::thread` + `Arc<ProcessorRegistry>`，每个 `.md` 文件独立线程渲染
- **结构化错误处理**：自定义 `SitegenError` 实现 `std::error::Error`，`?` 运算符传播，按类型打印针对性提示
- **多模块结构**：`src/lib.rs` 导出核心模块，`src/bin/main.rs` 仅负责入口与分发

## 快速开始

### 构建

```bash
# 进入项目目录
cd Inkwell

# 构建（首次会下载 pulldown-cmark 依赖）
cargo build --release

# 查看版本
inkwell version

# 创建示例站点源文件目录
inkwell new ./my-site

# 将输入输出目录写入配置文件
inkwell default ./my-site ./out

# 渲染 Markdown 目录为 HTML
inkwell build ./my-site ./out
