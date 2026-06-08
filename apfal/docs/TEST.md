# Project Foundry — 功能测试清单

## 运行测试

```bash
# 单元测试
cargo test -p apfal --lib

# 集成测试
cargo test -p apfal --test integration

# 全部测试
cargo test -p apfal
```

## 一、单元测试覆盖

### models.rs
| 测试点 | 描述 |
|--------|------|
| `ProjectType::label()` | 中英文项目类型标签 |
| `Language::toggle()` | Zh ↔ En 切换 |
| `Language::label()` / `display_name()` | 语言标识符 |
| `Language::default()` | 系统 locale 自动检测 |
| `CreateProjectParams` 序列化 | JSON 往返 |

### errors.rs
| 测试点 | 描述 |
|--------|------|
| `AppError` Display | 错误消息可读 |
| `From<io::Error>` | IO 错误自动转换 |
| `From<serde_json::Error>` | JSON 错误自动转换 |

### project/manager.rs
| 测试点 | 描述 |
|--------|------|
| `create_project_success` | 正常创建——文件夹已创建、Project 返回 |
| `create_project_parent_not_found` | 父目录不存在 → `PathNotFound` |
| `create_project_parent_is_file` | 父路径是文件 → `NotADirectory` |
| `create_project_already_exists` | 文件夹已存在 → `ProjectAlreadyExists` |
| `open_project_existing_dir` | 打开已有目录 → `Success` |
| `open_project_nonexistent` | 路径不存在 → `PathNotFound` |
| `open_project_duplicate_detected` | 重复打开 → `Duplicate` |
| `open_project_not_a_directory` | 路径是文件 → `NotADirectory` |
| `close_project_success` | 正常关闭 → 从列表移除 |
| `close_project_not_found` | 关闭不存在项目 → `ProjectNotFound` |
| `find_by_path_found` / `not_found` | 路径查找 |
| `find_by_id_found` / `not_found` | ID 查找 |
| `create_project_chinese_path` | 中文路径兼容 |
| `create_project_all_types` | Empty/React/Python 三种类型 |

### project/duplicate.rs
| 测试点 | 描述 |
|--------|------|
| `duplicate_detected_same_path` | 同路径 → 检测到 |
| `no_duplicate_different_paths` | 不同路径 → 无重复 |
| `no_duplicate_empty_list` | 空列表 → 无重复 |
| `duplicate_with_multiple_projects` | 多项目列表中精准匹配 |
| `canonicalize_valid_path` | 路径规范化 |
| `canonicalize_nonexistent_path` | 不存在的路径 → None |
| `expand_tilde_expands_home` | ~ 展开 |
| `expand_tilde_non_tilde_unchanged` | 非 ~ 路径不变 |
| `duplicate_with_relative_paths` | 规范化后比较 |

### project/recent.rs
| 测试点 | 描述 |
|--------|------|
| `add_new_entry` | 添加条目 |
| `add_duplicate_moves_to_top` | 重复添加→移到最前 |
| `truncates_over_max` | 超过 10 条截断 |
| `remove_entry` | 移除条目 |
| `remove_nonexistent_is_noop` | 移除不存在的条目 |
| `order_is_lifo` | LIFO 排序 |
| `save_and_load_roundtrip` | 持久化往返 |
| `empty_recent_projects` | 空列表状态 |

### lang.rs
| 测试点 | 描述 |
|--------|------|
| `toggle_language` | 中英双向切换 |
| `language_label` | 标识符 "zh"/"en" |
| `language_display_name` | 显示名 "中"/"EN" |
| `language_default_from_env` | 系统检测 |
| `language_serde_roundtrip` | JSON 序列化 |
| `preferences_default` | 默认中文 |

---

## 二、集成测试覆盖

| 测试 | 流程 |
|------|------|
| `full_flow_create_open_close` | 创建项目 → 打开同路径 → 检测到 Duplicate |
| `full_flow_two_projects_no_conflict` | 创建 A+B → 各自不冲突 → 逐个关闭 |
| `full_flow_recent_projects_update` | 创建 → 加入最近列表 → 再次添加移到最前 |
| `full_flow_language_toggle` | 中英切换 + JSON 序列化 |
| `full_flow_duplicate_then_focus` | 重复检测 → find_by_id 定位已有窗口 |
| `full_flow_error_cases` | 路径不存在、关闭不存在项目 |
| `full_flow_chinese_path` | 中文路径全流程 |

---

## 三、功能验证清单（手动）

### Welcome Screen
- [ ] 启动后显示 Welcome 窗口（1440×900）
- [ ] Logo 图标 + 标题 + 副标题显示正确
- [ ] "打开项目" / "新建项目" 按钮可点击
- [ ] 最近项目列表正确显示（空列表不崩溃）
- [ ] 版本号显示在底部

### 新建项目流程
- [ ] 点击"新建项目" → 弹出 NewProjectDialog
- [ ] 输入项目名称、路径、选择类型
- [ ] 点击"创建" → 文件夹在磁盘上创建
- [ ] 自动跳转到 Main IDE 窗口
- [ ] 项目面板显示新项目名称

### 打开项目流程
- [ ] 点击"打开项目" → 弹出 OpenProjectDialog
- [ ] 输入已有文件夹路径 → 点击"打开"
- [ ] 正常打开 → 跳转 IDE 窗口
- [ ] 文件夹已在 IDE 中打开 → 弹出 DuplicateWarning

### 重复检测
- [ ] DuplicateWarning 显示已有项目路径
- [ ] "切换到已打开项目" → 聚焦已有窗口
- [ ] "仍然打开" → 新窗口强制打开
- [ ] "取消" → 回到 OpenProjectDialog

### 中英切换
- [ ] 菜单栏右侧显示 "EN 中"
- [ ] 点击后所有 UI 文本即时切换
- [ ] 再次点击切回中文

### 多窗口
- [ ] 同时打开两个项目 → 两个独立 IDE 窗口
- [ ] 关闭所有 IDE 窗口 → Welcome 窗口自动出现
- [ ] 同一文件夹不能在不同窗口打开
