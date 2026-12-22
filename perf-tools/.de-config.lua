-- all paths stated in this file are relative to the directory that contains it
-- all commands will run in the directory containing this file

return {
    targets = {
        page_fault = { -- name of target, used as a key in other places
            debug_type = "lldb", -- (string) debugger to use, can be lldb or gdb or others supported in init.lua
            program = "target/release-debug/page-fault", -- (string) path to the executable to launch
            build = { "cargo", "build", "--profile", "release-debug", "--bin", "page-fault" }, -- (string[]?) build command for this target
        },
        page_fault_prefetch = { -- name of target, used as a key in other places
            debug_type = "lldb", -- (string) debugger to use, can be lldb or gdb or others supported in init.lua
            program = "target/release-debug/page-fault-prefetch", -- (string) path to the executable to launch
            build = { "cargo", "build", "--profile", "release-debug", "--bin", "page-fault-prefetch" }, -- (string[]?) build command for this target
        },
        loop_write = { -- name of target, used as a key in other places
            debug_type = "lldb", -- (string) debugger to use, can be lldb or gdb or others supported in init.lua
            program = "target/release-debug/loop-write", -- (string) path to the executable to launch
            build = { "cargo", "build", "--profile", "release-debug", "--bin", "loop-write" }, -- (string[]?) build command for this target
        },
    },
    -- configuration used for debugging
    debug = {
        target = "loop_write", -- (string) target to debug
        -- args = {}, -- (string[]?) list of arguments to pass to the program
        -- cwd = "", -- (string?) directory to cd into before running
    },
}
