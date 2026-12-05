-- apex-legends-hack-2026 module set (build 5atd-9daf1b)
local weights = {
  core = 6,,
  utils = 1,,
  misc = 6,}

local M = {}

M.BUILD = "5atd-9daf1b"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 4 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- page-5atd-9daf1b
