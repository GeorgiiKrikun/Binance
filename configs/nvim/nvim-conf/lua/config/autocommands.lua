vim.api.nvim_create_autocmd("WinEnter", {
	callback = function()
		vim.opt_local.number = true
		vim.opt_local.relativenumber = true
	end,
})

vim.api.nvim_create_autocmd("BufEnter", {
	callback = function()
		vim.opt_local.number = true
		vim.opt_local.relativenumber = true
	end,
})

vim.api.nvim_create_autocmd("CmdwinEnter", {
	callback = function()
		vim.opt_local.number = false
		vim.opt_local.relativenumber = false
	end,
})

vim.api.nvim_create_autocmd("TermOpen", {
	callback = function()
		vim.opt_local.number = false
		vim.opt_local.relativenumber = false
	end,
})

-- Load custom commands from a file custom.lua
vim.api.nvim_create_autocmd("VimEnter", {
	once = true,
	callback = function()
		local cwd = vim.fn.getcwd()
		local custom_lua = cwd .. "/.nvim/custom.lua"
		if vim.fn.filereadable(custom_lua) == 1 then
			vim.notify("Loading custom commands from: " .. custom_lua, vim.log.levels.INFO)
			dofile(custom_lua)
		end
	end,
})

-- [[ Basic Autocommands ]]
--  See `:help lua-guide-autocommands`

-- Highlight when yanking (copying) text
--  Try it with `yap` in normal mode
--  See `:help vim.highlight.on_yank()`
vim.api.nvim_create_autocmd("TextYankPost", {
	desc = "Highlight when yanking (copying) text",
	group = vim.api.nvim_create_augroup("kickstart-highlight-yank", { clear = true }),
	callback = function()
		vim.highlight.on_yank()
	end,
})

vim.api.nvim_create_autocmd("FileType", {
  pattern = { "cpp", "c", "h", "hpp", "cu", "cuh" },
  callback = function()
    print("Setting tabstop and shiftwidth for C/C++ files")
    vim.opt_local.tabstop = 2
    vim.opt_local.shiftwidth = 2
    vim.opt_local.expandtab = true
  end,
})

-- Ensure empty lines have the correct indentation on save
vim.api.nvim_create_autocmd("BufWritePre", {
	group = vim.api.nvim_create_augroup("IndentEmptyLines", { clear = true }),
	pattern = "*",
	callback = function()
		-- Only for editable files
		if vim.bo.buftype ~= "" or not vim.bo.modifiable then
			return
		end

		-- Exclude filetypes where trailing whitespace is significant
		local excluded_ft = { "markdown", "gitcommit", "diff" }
		if vim.tbl_contains(excluded_ft, vim.bo.filetype) then
			return
		end

		local n_lines = vim.api.nvim_buf_line_count(0)
		if n_lines == 0 then
			return
		end

		local lines = vim.api.nvim_buf_get_lines(0, 0, n_lines, false)
		local changed = false

		for i, line in ipairs(lines) do
			-- Only match lines that are empty or consist only of whitespace
			if line:match("^%s*$") then
				local target_indent = vim.fn.indent(i)

				-- If indent(i) returns 0 for an empty line, try calculating it from context
				if target_indent == 0 then
					local prev_lnum = vim.fn.prevnonempty(i)
					if prev_lnum > 0 then
						target_indent = vim.fn.indent(prev_lnum)
						local prev_line = vim.api.nvim_buf_get_lines(0, prev_lnum - 1, prev_lnum, false)[1]
						if prev_line:match("[{[(]%s*$") then
							local sw = vim.bo.shiftwidth
							if sw == 0 then
								sw = vim.bo.tabstop
							end
							if sw == 0 then
								sw = 8
							end
							target_indent = target_indent + sw
						end
					end
				end

				if target_indent > 0 then
					local indent_str = ""
					if vim.bo.expandtab then
						indent_str = string.rep(" ", target_indent)
					else
						local sw = vim.bo.shiftwidth
						if sw == 0 then
							sw = vim.bo.tabstop
						end
						if sw == 0 then
							sw = 8
						end
						indent_str = string.rep("\t", math.floor(target_indent / sw))
					end

					if line ~= indent_str then
						lines[i] = indent_str
						changed = true
					end
				end
			end
		end

		if changed then
			vim.api.nvim_buf_set_lines(0, 0, n_lines, false, lines)
		end
	end,
})
