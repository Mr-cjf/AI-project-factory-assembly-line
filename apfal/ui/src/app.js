// ===== Project Foundry — 前端应用入口 =====
const __TAURI__ = window.__TAURI_INTERNALS__;
const invoke = __TAURI__?.invoke;
const listen = __TAURI__?.listen;

function log(msg, data) {
    const entry = `[PF] ${new Date().toISOString().slice(11,23)} ${msg}`;
    console.log(entry, data ?? '');
    const el = document.getElementById('pf-log');
    if (el) { el.textContent += entry + '\n'; el.scrollTop = el.scrollHeight; }
}

// 防重入
let picking = false;
async function pickFolderSafe(inputId) {
    if (picking) { log('pick_folder rejected: already picking'); return; }
    picking = true;
    log('pick_folder start for ' + inputId);
    try {
        const folder = await invoke('pick_folder');
        log('pick_folder result=' + JSON.stringify(folder));
        if (folder) {
            document.getElementById(inputId).value = folder;
            if (inputId === 'op-path') loadOpenBrowser(folder);
        }
    } catch(e) {
        log('pick_folder ERROR: ' + e);
    } finally { picking = false; }
}

// 全局状态
let state = {
  openProjects: [],
  activeProjectId: null,
  recentProjects: [],
  language: 'zh',
  screen: 'welcome',
  openTabs: [],        // { path, name, content, dirty }
  activeTabIdx: 0,
};

// ===== 渲染入口 =====
function render() {
  const root = document.getElementById('app');
  if (!root) return;
  log('render screen=' + state.screen + ' lang=' + state.language);
  if (state.screen === 'welcome') renderWelcome(root);
  else if (state.screen === 'ide') renderIDE(root);
}

// ═══════════════════════ Welcome Screen ═══════════════════════
function renderWelcome(root) {
  root.innerHTML = `
    <div class="welcome-screen">
      <div class="welcome-content">
        <div class="logo-area">
          <span class="logo-icon">◈</span>
          <h1 class="app-name">Project Foundry</h1>
          <p class="app-subtitle">${t('subtitle')}</p>
        </div>
        <div class="btn-row">
          <button class="btn btn-secondary" id="btn-open">${t('openProject')}</button>
          <button class="btn btn-primary" id="btn-new">${t('newProject')}</button>
        </div>
        <hr class="divider" />
        <div class="recent-section">
          <h3 class="recent-title">${t('recentProjects')}</h3>
          ${state.recentProjects.length === 0
            ? `<p class="muted">${t('noRecent')}</p>`
            : state.recentProjects.map(r => `
              <div class="recent-item" data-path="${escHtml(r.path)}">
                <span>📁</span>
                <span class="recent-name">${escHtml(r.name)}</span>
                <span class="recent-path">${escHtml(r.path)}</span>
              </div>
            `).join('')}
        </div>
        <p class="version">${t('version')}</p>
        <pre id="pf-log" class="debug-log"></pre>
      </div>
    </div>
  `;

  document.getElementById('btn-open')?.addEventListener('click', () => showOpenDialog());
  document.getElementById('btn-new')?.addEventListener('click', () => showNewDialog());
  document.querySelectorAll('.recent-item').forEach(el => {
    el.addEventListener('click', () => {
      invoke('open_project', { params: { path: el.dataset.path } }).then(handleOpenResult);
    });
  });
}

// ═══════════════════════ IDE Screen ═══════════════════════
function renderIDE(root) {
  const project = state.openProjects.find(p => p.id === state.activeProjectId);
  const activeTab = state.openTabs[state.activeTabIdx];

  root.innerHTML = `
    <div class="ide-screen">
      <div class="menu-bar">
        <span class="menu-item" id="menu-file">${t('file')}</span>
        <span class="lang-toggle" id="lang-btn">${state.language === 'zh' ? 'EN 中' : '中 EN'}</span>
      </div>
      <div class="toolbar">
        <span id="tb-new-file" title="${t('newFile')}">📄</span>
        <span id="tb-open-file" title="${t('open')}">📂</span>
        <span id="tb-save" title="${t('save')}">💾</span>
        <span id="tb-undo" title="${t('undo')}">↩</span>
        <span id="tb-redo" title="${t('redo')}">↪</span>
        <span id="tb-run" title="${t('run')}">▶</span>
      </div>
      <div class="ide-body">
        <div class="sidebar">
          <div class="panel-header">${t('projectFiles')}</div>
          <div class="project-header">▼ ${escHtml(project?.name ?? '')}</div>
          <div class="file-tree" id="file-tree">
            <div class="tree-item muted">${t('loading')}</div>
          </div>
        </div>
        <div class="editor-area">
          <div class="tab-bar" id="tab-bar">
            ${state.openTabs.length === 0
              ? ''
              : state.openTabs.map((t, i) => `
                <span class="tab ${i === state.activeTabIdx ? 'active' : ''}"
                      data-tabidx="${i}" title="${escHtml(t.path)}">
                  ${escHtml(t.name)}
                  <span class="tab-close" data-close="${i}">×</span>
                </span>
              `).join('')}
          </div>
          <div class="editor-body" id="editor-body">
            ${activeTab
              ? `<div class="gutter" id="gutter"></div>
                 <div class="code"><pre id="code-content">${escHtml(activeTab.content)}</pre></div>`
              : `<div class="empty-editor">${t('openFileHint')}</div>`
            }
          </div>
        </div>
      </div>
      <div class="status-bar">
        <span>${escHtml(project?.root_path ?? '')}</span>
        <span class="git-branch">main</span>
        <span>UTF-8</span>
        <span class="cursor-pos">${activeTab ? lineCount(activeTab.content) : '—'}</span>
      </div>
    </div>
  `;

  // 语言切换
  document.getElementById('lang-btn')?.addEventListener('click', async () => {
    try { await invoke('toggle_language'); } catch(e) { log('lang toggle ERROR: ' + e); }
  });

  // 工具栏按钮
  document.getElementById('tb-new-file')?.addEventListener('click', () => {
    const name = prompt(t('newFileName'));
    if (name && project) {
      const path = project.root_path + '/' + name;
      invoke('write_file', { path, content: '' }).then(() => openFile(path, name)).catch(e => log('new file: ' + e));
    }
  });
  document.getElementById('tb-save')?.addEventListener('click', () => saveActiveTab());
  document.getElementById('tb-run')?.addEventListener('click', () => log('运行: 尚未实现'));

  // Tab 切换
  document.getElementById('tab-bar')?.addEventListener('click', (e) => {
    const tabIdx = e.target.dataset.tabidx;
    const closeIdx = e.target.dataset.close;
    if (closeIdx !== undefined) {
      e.stopPropagation();
      closeTab(parseInt(closeIdx));
    } else if (tabIdx !== undefined) {
      state.activeTabIdx = parseInt(tabIdx);
      render();
    }
  });

  // 加载文件树
  if (project?.root_path) loadFileTree(project.root_path, '');
}

// ═══════════════════════ 文件树（递归展开） ═══════════════════════
async function loadFileTree(rootPath, subPath) {
  const fullPath = subPath ? rootPath + '/' + subPath : rootPath;
  const containerId = 'tree-' + (subPath || 'root');
  const parentEl = document.getElementById(containerId)?.querySelector('.tree-children') || document.getElementById('file-tree');

  log('loadFileTree: ' + fullPath);
  try {
    const entries = await invoke('read_dir', { path: fullPath });
    const html = entries.map(e => {
      const entryPath = subPath ? subPath + '/' + e.name : e.name;
      const entryId = 'tree-' + entryPath.replace(/[^a-zA-Z0-9_一-鿿]/g, '_');
      if (e.is_dir) {
        return `<div class="tree-item dir" id="${entryId}" data-path="${escHtml(entryPath)}" data-dir="true">
          <span class="tree-arrow">▶</span><span>📁 ${escHtml(e.name)}</span>
          <div class="tree-children" style="display:none"></div>
        </div>`;
      }
      return `<div class="tree-item file" id="${entryId}" data-path="${escHtml(entryPath)}" data-dir="false">
        <span style="padding-left:14px">📄 ${escHtml(e.name)}</span>
      </div>`;
    }).join('');

    if (parentEl) parentEl.innerHTML = html;

    // 绑定目录点击展开
    parentEl?.querySelectorAll('.tree-item.dir').forEach(el => {
      el.addEventListener('click', async (e) => {
        e.stopPropagation();
        const children = el.querySelector('.tree-children');
        const arrow = el.querySelector('.tree-arrow');
        if (children.style.display === 'none') {
          children.style.display = 'block';
          arrow.textContent = '▼';
          await loadFileTree(rootPath, el.dataset.path);
        } else {
          children.style.display = 'none';
          arrow.textContent = '▶';
        }
      });
    });

    // 绑定文件点击打开
    parentEl?.querySelectorAll('.tree-item.file').forEach(el => {
      el.addEventListener('click', (e) => {
        e.stopPropagation();
        const fullFilePath = rootPath + '/' + el.dataset.path;
        openFile(fullFilePath, el.dataset.path.split('/').pop());
      });
    });
  } catch(e) {
    log('read_dir ERROR: ' + e);
    if (parentEl) parentEl.innerHTML = `<div class="tree-item muted">${t('loadError')}: ${e}</div>`;
  }
}

// ═══════════════════════ 编辑器 Tab 管理 ═══════════════════════
async function openFile(path, name) {
  // 去重
  const existingIdx = state.openTabs.findIndex(t => t.path === path);
  if (existingIdx >= 0) {
    state.activeTabIdx = existingIdx;
    render();
    return;
  }

  log('openFile: ' + path);
  try {
    const content = await invoke('read_file', { path });
    state.openTabs.push({ path, name, content, dirty: false });
    state.activeTabIdx = state.openTabs.length - 1;
    render();
  } catch(e) {
    log('read_file ERROR: ' + e);
  }
}

function closeTab(idx) {
  state.openTabs.splice(idx, 1);
  if (state.openTabs.length === 0) {
    state.activeTabIdx = 0;
  } else if (state.activeTabIdx >= state.openTabs.length) {
    state.activeTabIdx = state.openTabs.length - 1;
  }
  render();
}

async function saveActiveTab() {
  const tab = state.openTabs[state.activeTabIdx];
  if (!tab) return;
  log('saveFile: ' + tab.path);
  try {
    // 从编辑器 DOM 中读取当前内容
    const codeEl = document.getElementById('code-content');
    if (codeEl) tab.content = codeEl.textContent;
    await invoke('write_file', { path: tab.path, content: tab.content });
    tab.dirty = false;
    log('文件已保存');
  } catch(e) {
    log('write_file ERROR: ' + e);
  }
}

// ═══════════════════════ 对话框 ═══════════════════════

// --- New Project ---
function showNewDialog() {
  const html = `
    <div class="modal-overlay" id="new-dlg">
      <div class="modal-card">
        <h2>${t('newProjectTitle')}</h2>
        <p class="muted">${t('newProjectDesc')}</p>
        <label>${t('projectName')}</label>
        <input id="np-name" class="input" value="my-new-project" />
        <label>${t('location')}</label>
        <div class="input-row">
          <input id="np-path" class="input flex-1" value="${state.recentProjects[0]?.path ?? '~/projects'}" />
          <button class="btn btn-card" id="np-browse">${t('browse')}</button>
        </div>
        <label>${t('projectType')}</label>
        <div class="type-row">
          <button class="type-opt selected" id="np-empty">${t('emptyProject')}</button>
          <button class="type-opt" id="np-react">React</button>
          <button class="type-opt" id="np-python">Python</button>
        </div>
        <div class="btn-row-end">
          <button class="btn btn-secondary" id="np-cancel">${t('cancel')}</button>
          <button class="btn btn-primary" id="np-create">${t('create')}</button>
        </div>
      </div>
    </div>`;

  const overlay = document.createElement('div');
  overlay.innerHTML = html;
  document.body.appendChild(overlay.firstElementChild);

  document.getElementById('np-browse')?.addEventListener('click', () => pickFolderSafe('np-path'));

  let selectedType = 'empty';
  ['np-empty', 'np-react', 'np-python'].forEach(id => {
    document.getElementById(id)?.addEventListener('click', (e) => {
      document.querySelectorAll('#new-dlg .type-opt').forEach(b => b.classList.remove('selected'));
      e.target.classList.add('selected');
      selectedType = id === 'np-empty' ? 'empty' : id === 'np-react' ? 'react' : 'python';
    });
  });

  document.getElementById('np-cancel')?.addEventListener('click', () => document.getElementById('new-dlg')?.remove());
  document.getElementById('np-create')?.addEventListener('click', () => {
    const name = document.getElementById('np-name')?.value || 'my-project';
    const parentPath = document.getElementById('np-path')?.value || '~/projects';
    invoke('create_project', { params: { name, parent_path: parentPath, project_type: selectedType } })
      .then(project => {
        document.getElementById('new-dlg')?.remove();
        state.screen = 'ide';
        state.activeProjectId = project.id;
        state.openProjects.push(project);
        render();
      });
  });
}

// --- Open Project ---
function showOpenDialog() {
  const html = `
    <div class="modal-overlay" id="open-dlg">
      <div class="modal-card wide">
        <h2>${t('openProjectTitle')}</h2>
        <p class="muted">${t('openProjectDesc')}</p>
        <label>${t('folderPath')}</label>
        <div class="input-row">
          <input id="op-path" class="input flex-1 accent" value="" />
          <button class="btn btn-card" id="op-browse">${t('browse')}</button>
        </div>
        <label>${t('folderBrowser')}</label>
        <div class="browser-box" id="browser-box">
          <div class="tree-item muted">${t('selectFolder')}</div>
        </div>
        <div class="btn-row-end">
          <button class="btn btn-secondary" id="op-cancel">${t('cancel')}</button>
          <button class="btn btn-primary" id="op-open">${t('open')}</button>
        </div>
      </div>
    </div>`;

  const overlay = document.createElement('div');
  overlay.innerHTML = html;
  document.body.appendChild(overlay.firstElementChild);

  document.getElementById('op-browse')?.addEventListener('click', () => pickFolderSafe('op-path'));
  document.getElementById('op-cancel')?.addEventListener('click', () => document.getElementById('open-dlg')?.remove());
  document.getElementById('op-open')?.addEventListener('click', () => {
    const path = document.getElementById('op-path')?.value || '';
    invoke('open_project', { params: { path } }).then(handleOpenResult);
  });

  // 路径输入变更时自动加载文件浏览器
  const pathInput = document.getElementById('op-path');
  pathInput?.addEventListener('keyup', () => loadOpenBrowser(pathInput.value));
  pathInput?.addEventListener('change', () => loadOpenBrowser(pathInput.value));

  // 文件浏览器点击
  document.getElementById('browser-box')?.addEventListener('click', (e) => {
    const item = e.target.closest('.tree-item');
    if (!item || item.dataset.path === '..') return;
    const clickedPath = item.dataset.path;
    if (clickedPath) {
      if (item.dataset.dir === 'true') {
        loadOpenBrowser(clickedPath);
      }
      document.getElementById('op-path').value = clickedPath;
    }
  });
}

async function loadOpenBrowser(dirPath) {
  const box = document.getElementById('browser-box');
  if (!box || !dirPath) return;
  log('loadOpenBrowser: ' + dirPath);
  try {
    // 先规范化：向上取父目录
    let browsePath = dirPath;
    try { await invoke('read_dir', { path: browsePath }); } catch(_) {
      // 输入的可能是文件路径或不存在，取父目录
      const lastSep = Math.max(browsePath.lastIndexOf('/'), browsePath.lastIndexOf('\\'));
      if (lastSep > 0) browsePath = browsePath.substring(0, lastSep);
    }

    const entries = await invoke('read_dir', { path: browsePath });
    // 父目录可点击
    let html = `<div class="tree-item" data-path="${escHtml(parentPath(browsePath))}" data-dir="true">📁 ..</div>`;
    html += entries.filter(e => e.is_dir).map(e => {
      const entryPath = browsePath.replace(/\\/g, '/').replace(/\/$/, '') + '/' + e.name;
      return `<div class="tree-item" data-path="${escHtml(entryPath)}" data-dir="true">📁 ${escHtml(e.name)}</div>`;
    }).join('');
    box.innerHTML = html;
  } catch(e) {
    log('loadOpenBrowser ERROR: ' + e);
    box.innerHTML = `<div class="tree-item muted">${t('loadError')}: ${e}</div>`;
  }
}

function parentPath(path) {
    const cleaned = path.replace(/[\\/]$/, '');
    const lastSep = Math.max(cleaned.lastIndexOf('/'), cleaned.lastIndexOf('\\'));
    return lastSep > 0 ? cleaned.substring(0, lastSep) : '/';
}

// --- 打开结果处理 ---
function handleOpenResult(result) {
  if (result.Success) {
    document.getElementById('open-dlg')?.remove();
    document.getElementById('new-dlg')?.remove();
    const p = result.Success;
    state.screen = 'ide';
    state.activeProjectId = p.id;
    state.openProjects = state.openProjects.filter(x => x.id !== p.id);
    state.openProjects.push(p);
    render();
  } else if (result.Duplicate) {
    showDuplicateWarning(result.Duplicate.existing_project, result.Duplicate.requested_path);
  }
}

// --- Duplicate Warning ---
function showDuplicateWarning(existing, requestedPath) {
  const html = `
    <div class="modal-overlay" id="dup-dlg">
      <div class="modal-card narrow centered">
        <span class="warn-icon">⚠</span>
        <h2>${t('duplicateTitle')}</h2>
        <p>${t('duplicateMsg1')}</p>
        <p class="muted">${t('duplicateMsg2')}</p>
        <div class="dup-info-box">
          <span>📂</span>
          <span>${escHtml(existing.name)}  •  ${escHtml(existing.root_path)}</span>
        </div>
        <div class="btn-col">
          <button class="btn btn-primary full" id="dup-switch">${t('switchToOpen')}</button>
          <button class="btn btn-card full" id="dup-anyway">${t('openAnyway')}</button>
          <button class="btn btn-secondary full" id="dup-cancel">${t('cancel')}</button>
        </div>
      </div>
    </div>`;

  const overlay = document.createElement('div');
  overlay.innerHTML = html;
  document.body.appendChild(overlay.firstElementChild);

  const cleanup = () => document.getElementById('dup-dlg')?.remove();

  document.getElementById('dup-switch')?.addEventListener('click', () => {
    invoke('switch_to_project', { projectId: existing.id }).then(() => {
      state.screen = 'ide';
      state.activeProjectId = existing.id;
      cleanup();
      render();
    });
  });
  document.getElementById('dup-anyway')?.addEventListener('click', () => {
    invoke('open_anyway', { path: requestedPath }).then(project => {
      state.screen = 'ide';
      state.activeProjectId = project.id;
      state.openProjects.push(project);
      cleanup();
      render();
    });
  });
  document.getElementById('dup-cancel')?.addEventListener('click', cleanup);
}

// ═══════════════════════ i18n ═══════════════════════
function t(key) {
  const map = {
    zh: {
      subtitle: '跨平台项目管理 IDE · 中英双语切换',
      openProject: '打开项目', newProject: '新建项目',
      recentProjects: '最近项目', noRecent: '暂无最近项目',
      version: '版本 2025.2 · Build #PF-252.508',
      file: '文件', open: '打开', new_: '新建', save: '保存', undo: '撤销', redo: '重做', run: '运行',
      newFile: '新建文件', newFileName: '输入新文件名',
      projectFiles: '项目文件', loading: '加载中...', loadError: '加载失败',
      openFileHint: '从左侧文件树点击文件以打开',
      lineCol: '第 8 行, 第 23 列',
      newProjectTitle: '新建项目', newProjectDesc: '从文件夹创建新项目',
      projectName: '项目名称', location: '项目位置', projectType: '项目类型',
      emptyProject: '空白项目', browse: '浏览', cancel: '取消', create: '创建',
      openProjectTitle: '打开项目', openProjectDesc: '选择要打开的项目文件夹',
      folderPath: '文件夹路径', folderBrowser: '文件夹浏览', selectFolder: '请选择或输入文件夹路径...',
      duplicateTitle: '项目重复', duplicateMsg1: '此文件夹已在其他项目中打开。',
      duplicateMsg2: '再次打开可能导致冲突。',
      switchToOpen: '切换到已打开项目', openAnyway: '仍然打开',
    },
    en: {
      subtitle: 'Cross-platform project management IDE',
      openProject: 'Open Project', newProject: 'New Project',
      recentProjects: 'Recent Projects', noRecent: 'No recent projects',
      version: 'Version 2025.2 · Build #PF-252.508',
      file: 'File', open: 'Open', new_: 'New', save: 'Save', undo: 'Undo', redo: 'Redo', run: 'Run',
      newFile: 'New File', newFileName: 'Enter new file name',
      projectFiles: 'Project Files', loading: 'Loading...', loadError: 'Load error',
      openFileHint: 'Click a file from the tree to open it',
      lineCol: 'Ln 8, Col 23',
      newProjectTitle: 'New Project', newProjectDesc: 'Create a new project from a folder',
      projectName: 'Project name', location: 'Location', projectType: 'Project type',
      emptyProject: 'Empty Project', browse: 'Browse', cancel: 'Cancel', create: 'Create',
      openProjectTitle: 'Open Project', openProjectDesc: 'Select a project folder to open',
      folderPath: 'Folder path', folderBrowser: 'Folder browser', selectFolder: 'Select or enter a folder path...',
      duplicateTitle: 'Duplicate Project', duplicateMsg1: 'This folder is already open in another project.',
      duplicateMsg2: 'Opening it again may cause conflicts.',
      switchToOpen: 'Switch to Open Project', openAnyway: 'Open Anyway',
    }
  };
  return map[state.language]?.[key] ?? map['zh']?.[key] ?? key;
}

function escHtml(s) {
  if (!s) return '';
  return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

function lineCount(content) {
  if (!content) return '—';
  const lines = content.split('\n').length;
  return state.language === 'zh' ? `共 ${lines} 行` : `${lines} lines`;
}

// ═══════════════════════ 启动 ═══════════════════════
async function init() {
  try {
    const snapshot = await invoke('get_state');
    state.openProjects = snapshot.open_projects || [];
    state.activeProjectId = snapshot.active_project_id;
    state.recentProjects = snapshot.recent_projects || [];
    state.language = snapshot.language || 'zh';
  } catch (_) {}

  if (state.openProjects.length > 0 && state.activeProjectId) {
    state.screen = 'ide';
  } else {
    state.screen = 'welcome';
  }

  render();

  try {
    await listen('state-update', (event) => {
      const s = event.payload;
      state.openProjects = s.open_projects || [];
      state.activeProjectId = s.active_project_id;
      state.recentProjects = s.recent_projects || [];
      state.language = s.language || 'zh';
      render();
    });
  } catch (_) {}
}

document.addEventListener('DOMContentLoaded', init);
