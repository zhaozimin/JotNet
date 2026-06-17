// ============================================================================
//  clean.js - 跨平台清理构建产物 dist/
// ============================================================================
'use strict';
const fs = require('fs');
const path = require('path');
fs.rmSync(path.join(__dirname, '..', 'dist'), { recursive: true, force: true });
console.log('[clean] dist/ 已清理');
