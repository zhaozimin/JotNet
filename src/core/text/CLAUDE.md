# core/text/
> L2 | 父级: ../CLAUDE.md

## 成员清单
date-format.ts: moment 风格格式化最小实现，支持 YYYY/MM/DD/HH/mm/ss/dddd 等 token 与 [字面量] 转义，自造而非引入 moment(避免数十 KB 依赖)
template.ts: {{token}} 占位符渲染，统一 date/time/datetime/weekday/clipboard/date:自定义格式，TemplateContext 注入 now/clipboard 保持纯净

## 角色
最底层文本基元，被 content-processor 与 target-resolver 复用。time 类动态值全走同一套 token 系统，无逐值分支。

法则: 成员完整·一行一文件·父级链接·技术词前置

[PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
