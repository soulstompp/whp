<?php
// A throw out of the handler that nothing catches, its trace showing the handler's call.
function h($n, $s, $f, $l) { throw new Exception("from h: $s"); }
set_error_handler('h');
function f() { return $u; }
f();
