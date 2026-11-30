<?php
echo "backtraces ", ini_get('fatal_error_backtraces'), "\n";
function f($n) { return str_repeat('x', $n); }
function g() { return f(40 * 1024 * 1024); }
g();
