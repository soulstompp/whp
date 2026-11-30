<?php
// call_user_func and call_user_func_array taken away by disable_functions: PHP throws before
// their arguments run.
function arg() { echo "argument ran\n"; return "strlen"; }
try { var_dump(call_user_func(arg(), "xxx")); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { var_dump(call_user_func_array(arg(), ["xxx"])); } catch (Error $e) { echo $e->getMessage(), "\n"; }
var_dump(function_exists("call_user_func"), is_callable("call_user_func_array"));
