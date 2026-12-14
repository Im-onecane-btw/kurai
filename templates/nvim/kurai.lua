-- kurai: colorscheme от палитры шелла
vim.cmd("highlight clear")
if vim.fn.exists("syntax_on") == 1 then
  vim.cmd("syntax reset")
end
vim.o.background = "{{_mode}}"
vim.g.colors_name = "kurai"
local h = vim.api.nvim_set_hl
local c = {
  bg = "{{bg}}", panel = "{{panel}}", surface = "{{surface}}",
  text = "{{text}}", dim = "{{text_dim}}", faint = "{{text_faint}}",
  accent = "{{accent}}", error = "{{error}}", ok = "{{ok}}",
  warn = "{{warn}}", ember = "{{ember}}", glow = "{{glow}}",
  border = "{{border}}", selection = "{{selection}}",
}
h(0, "Normal", { fg = c.text, bg = c.bg })
h(0, "NormalFloat", { fg = c.text, bg = c.panel })
h(0, "Comment", { fg = c.faint, italic = true })
h(0, "Constant", { fg = c.warn })
h(0, "String", { fg = c.ok })
h(0, "Number", { fg = c.warn })
h(0, "Identifier", { fg = c.text })
h(0, "Function", { fg = c.accent })
h(0, "Statement", { fg = c.error })
h(0, "Keyword", { fg = c.error })
h(0, "Operator", { fg = c.ember })
h(0, "Type", { fg = c.glow })
h(0, "Special", { fg = c.ember })
h(0, "Error", { fg = c.error })
h(0, "Todo", { fg = c.warn, bold = true })
h(0, "Visual", { bg = c.selection })
h(0, "Search", { fg = c.bg, bg = c.accent })
h(0, "IncSearch", { fg = c.bg, bg = c.ember })
h(0, "StatusLine", { fg = c.text, bg = c.panel })
h(0, "StatusLineNC", { fg = c.dim, bg = c.panel })
h(0, "TabLine", { fg = c.dim, bg = c.panel })
h(0, "TabLineSel", { fg = c.accent, bg = c.surface })
h(0, "Directory", { fg = c.accent })
h(0, "Title", { fg = c.accent, bold = true })
h(0, "LineNr", { fg = c.faint })
h(0, "SignColumn", { fg = c.dim, bg = c.bg })
h(0, "VertSplit", { fg = c.border })
h(0, "WinSeparator", { fg = c.border })
h(0, "Pmenu", { fg = c.text, bg = c.panel })
h(0, "PmenuSel", { fg = c.bg, bg = c.accent })
h(0, "DiagnosticError", { fg = c.error })
h(0, "DiagnosticWarn", { fg = c.warn })
h(0, "DiagnosticInfo", { fg = c.glow })
h(0, "DiagnosticOk", { fg = c.ok })
