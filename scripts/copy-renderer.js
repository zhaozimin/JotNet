// ============================================================================
//  copy-renderer.js - 将渲染层静态资源(html/css/js)复制到 dist/renderer
//  渲染层是纯 JS/HTML, 不经 tsc 编译, 故需独立拷贝步骤。跨平台纯 Node 实现。
// ============================================================================
'use strict';
const fs = require('fs');
const path = require('path');

const src = path.join(__dirname, '..', 'src', 'renderer');
const dst = path.join(__dirname, '..', 'dist', 'renderer');

fs.mkdirSync(dst, { recursive: true });
let count = 0;
for (const name of fs.readdirSync(src)) {
  if (name === 'CLAUDE.md') continue; // 文档不入产物
  fs.copyFileSync(path.join(src, name), path.join(dst, name));
  count++;
}
console.log(`[copy-renderer] ${count} 个渲染资源 -> dist/renderer`);
