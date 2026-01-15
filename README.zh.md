# skillpkg

[English](README.md) | [中文](README.zh.md) | [日本語](README.ja.md) | [Français](README.fr.md)

Claude Code Skills的 TUI 包管理器。

## 功能

- 从注册表浏览并安装skill
- 管理已安装的skill包
- 切换版本（git 提交）
- 按项目安装（安装到 `.claude/skills/`）

## 安装

```bash
cargo install --git https://github.com/mofa-org/skillpkg
```

或从源码构建：

```bash
git clone https://github.com/mofa-org/skillpkg
cd skillpkg
cargo build --release
```

## 使用方法

在你的项目目录中运行 `skillpkg`：

```bash
cd /path/to/your-project
skillpkg
```

### 键盘操作

**主菜单：**
- `↑/↓` 或 `j/k` - 导航
- `Enter` - 选择
- `q` 或 `Ctrl+C` - 退出

**浏览注册表：**
- `↑/↓` - 导航包
- `Enter` - 查看包详情
- `i` - 安装包
- `q` - 返回

**已安装包：**
- `↑/↓` - 导航
- `Enter` - 查看详情
- `u` - 更新包
- `d` - 卸载包
- `q` - 返回

**版本选择：**
- `↑/↓` - 导航提交
- `Enter` - 切换到所选版本
- `q` - 返回

## 包清单格式

包定义在 `packages/` 目录下的 JSON 文件中：

```json
{
  "name": "package-name",
  "description": "skill包描述",
  "source": "https://github.com/owner/repo/tree/branch/path/to/skills",
  "auto_prefix": true
}
```

- `name`: 包标识（当 `auto_prefix` 为 true 时用作前缀）
- `description`: 便于阅读的描述
- `source`: 指向 skills 根目录的 GitHub URL（仓库根目录或类似 `https://github.com/ZhangHanDong/makepad-skills/tree/main/skills` 的子目录，必须是 HTTPS URL，不能是 SSH）
- `auto_prefix`: 若为 true，安装的 skill 目录会以包名作为前缀

## 贡献

如需新增skill包，请提交 PR。我们通过 PR 接受新skill，便于索引。

1. Fork 本仓库并创建分支。
2. 在 `packages/` 下新增一个 JSON 清单文件（`name` 唯一，`source` 准确，`description` 清晰）。
3. 确认清单符合上述格式。
4. 提交 PR，并附上简要说明。

## 本地状态

skillpkg 将安装状态保存在 `.claude/skills/.installed.json`：

```json
{
  "packages": {
    "package-name": {
      "source": "https://github.com/...",
      "commit": "abc1234...",
      "auto_prefix": true,
      "installed_at": "2025-01-16T00:00:00Z",
      "skills": ["package-name-skill1", "package-name-skill2"]
    }
  }
}
```

## 许可证

Apache-2.0
