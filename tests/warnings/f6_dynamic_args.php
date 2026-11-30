<?php
// func_get_args() and func_num_args() called other than by their names: PHP throws, naming
// the call a dynamic one, or the global scope where the page's own top level calls them.
function t($c) {
    try { var_dump($c()); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
}
function f($x = 1) {
    $g = 'func_num_args';
    $h = 'FUNC_GET_ARGS';
    t(fn() => $g());
    t(fn() => $h());
    try { var_dump($g()); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(call_user_func($g)); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(call_user_func_array($h, [])); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(call_user_func('func_num_args')); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(call_user_func_array('Func_Get_Args', [])); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(\call_user_func('func_' . 'num_args')); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(call_user_func('\func_num_args')); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(array_map('func_num_args', [1])); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(array_map('func_get_args', [1])); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump($g(1, 2)); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { var_dump(func_num_args(1)); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { $c = $g(...); var_dump($c()); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { $c = func_get_args(...); var_dump($c()); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { $c = Closure::fromCallable('func_num_args'); var_dump($c()); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    t(fn() => ('func_num_args')());
    t(fn() => [$g][0]());
    var_dump(func_num_args(), func_get_args());
}
f(1, 2);
function g() { $g = 'func_get_args'; return $g(); }
try { g(); } catch (Error $e) { echo $e, "\n"; }
try { array_map('func_num_args', [5]); } catch (Error $e) { echo $e, "\n"; }
try { call_user_func('func_num_args', 'a', 2); } catch (Error $e) { echo $e, "\n"; }
try { $g = 'func_get_args'; var_dump($g()); } catch (Throwable $e) { echo $e, "\n"; }
try { var_dump(call_user_func('func_num_args')); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { $g = 'func_num_args'; var_dump(call_user_func($g)); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { $c = func_get_args(...); var_dump($c()); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { func_get_args(); } catch (Error $e) { echo $e, "\n"; }
