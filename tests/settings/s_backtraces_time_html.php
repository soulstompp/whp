<?php
echo "backtraces ", ini_get('fatal_error_backtraces'), "\n";
function f() { while (true) {} }
function g() { f(); }
g();
