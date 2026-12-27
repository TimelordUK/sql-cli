-- SQL CLI Formatter Module
-- SQL query formatting using the CLI's AST formatter. There is no text-based
-- fallback: without a parse it can only guess, and guessing changed queries.

local M = {}
local utils = require('sql-cli.utils')

-- Format SQL query at cursor
function M.format_query_at_cursor(config, state)
  local bufnr = vim.api.nvim_get_current_buf()
  local cursor_line = vim.fn.line('.')
  local lines = vim.api.nvim_buf_get_lines(bufnr, 0, -1, false)

  -- Find query boundaries using the same logic as execute_at_cursor
  local start_line, end_line = utils.find_query_at_cursor(lines, cursor_line)

  if not start_line then
    vim.notify("No SQL statement found at cursor", vim.log.levels.WARN)
    return
  end

  -- Preserve leading comments (like data hints)
  local preserved_comments = {}
  local actual_query_start = start_line

  -- Scan for leading comment lines to preserve
  for i = start_line, end_line do
    local line = lines[i]
    if line and line:match("^%s*%-%-") then
      -- This is a comment line
      table.insert(preserved_comments, line)
      actual_query_start = i + 1
    else
      -- Found first non-comment line, stop
      break
    end
  end

  -- Handle terminators (semicolon or GO)
  local terminator = ""
  local last_line = lines[end_line]
  if last_line then
    if last_line:match(";%s*$") then
      terminator = ";"
      lines[end_line] = last_line:gsub(";%s*$", "")
    elseif last_line:upper():match("^%s*GO%s*$") then
      terminator = "GO"
      end_line = end_line - 1  -- Exclude the GO line
    end
  end

  -- Extract the FULL query including comments (not from actual_query_start)
  -- We'll let the CLI handle comment preservation
  local query_lines = vim.list_slice(lines, start_line, end_line)
  local query = table.concat(query_lines, "\n")

  -- Debug output
  if config.debug_format then
    vim.notify("Original query: " .. query:sub(1, 100), vim.log.levels.INFO)
  end

  -- Format the query
  local formatted, err = M.format_sql(query, config)

  -- On failure leave the buffer exactly as it was
  if not formatted then
    vim.notify("Query not formatted, left unchanged: " .. err, vim.log.levels.WARN)
    return
  end

  -- Debug formatted result
  if config.debug_format then
    vim.notify("Formatted result length: " .. #formatted, vim.log.levels.INFO)
    vim.notify("Formatted (first 100): " .. formatted:sub(1, 100), vim.log.levels.INFO)
  end

  -- Split formatted query into lines
  local new_lines = vim.split(formatted, "\n")

  -- Add terminator back if it was present
  if terminator == ";" then
    if new_lines[#new_lines]:find("--", 1, true) then
      -- On the same line, the comment would swallow the terminator
      table.insert(new_lines, ";")
    else
      new_lines[#new_lines] = new_lines[#new_lines] .. ";"
    end
  elseif terminator == "GO" then
    table.insert(new_lines, "GO")
  end

  -- Note: No need to manually prepend preserved comments anymore
  -- The CLI now handles comment preservation with --preserve-comments flag

  -- Replace the lines in the buffer
  vim.api.nvim_buf_set_lines(bufnr, start_line - 1, end_line, false, new_lines)

  vim.notify("Query formatted", vim.log.levels.INFO)
end

-- Format with the CLI. Returns the formatted SQL, or nil and the reason.
function M.format_sql(query, config)
  local command, err = utils.get_command_path(config.command)
  if not command then
    return nil, err
  end

  -- Build format command with options
  local format_cmd = {command, "--format"}

  -- Add comment preservation flag (enabled by default for better UX)
  table.insert(format_cmd, "--preserve-comments")

  -- Add user preferences
  if config.format and config.format.lowercase then
    table.insert(format_cmd, "--lowercase")
  end
  if config.format and config.format.compact then
    table.insert(format_cmd, "--compact")
  end
  if config.format and config.format.tabs then
    table.insert(format_cmd, "--tabs")
  end

  -- A list, not a string, so that a path containing spaces works
  local result = vim.trim(vim.fn.system(format_cmd, query))

  if vim.v.shell_error ~= 0 then
    return nil, result ~= "" and result or ("sql-cli exited with code " .. vim.v.shell_error)
  end
  if result == "" then
    return nil, "sql-cli returned nothing"
  end

  return result
end

-- Test the formatter directly (for debugging)
function M.test_formatter(config)
  local test_query = "SELECT a, b FROM table WHERE x = 1"
  vim.notify("Testing formatter with: " .. test_query, vim.log.levels.INFO)

  local result, err = M.format_sql(test_query, config)
  if result then
    vim.notify("Result: " .. result, vim.log.levels.INFO)
  else
    vim.notify("Formatter failed: " .. err, vim.log.levels.ERROR)
  end
end

return M