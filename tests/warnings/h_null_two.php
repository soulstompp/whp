<?php
// Two nulls in one call: each deprecation calls the handler in turn, in the arguments' order,
// before the built-in runs; a throw at the second runs nothing more; a handler set or restored
// by the first takes the second.
function h($n, $s, $f, $l) { echo "h $n $s $l\n"; return true; }
set_error_handler('h');
var_dump(strcmp(null, null));
var_dump(array_slice([1, 2, 3], null, null, null));
var_dump(str_contains(null,
  null));
var_dump(str_pad(null, strlen(null)));
function h2($n, $s, $f, $l) { echo "h2 $s\n"; static $c = 0; if (++$c == 2) throw new Exception("second"); return true; }
set_error_handler('h2');
try { var_dump(strcmp(null, null)); } catch (Exception $e) { echo "caught ", $e->getMessage(), "\n"; }
set_error_handler('h');
function r($n, $s, $f, $l) { echo "r\n"; restore_error_handler(); return true; }
set_error_handler('r');
var_dump(strcmp(null, null));
function s($n, $s, $f, $l) { echo "s1\n"; set_error_handler(function ($n, $s) { echo "s2 $s\n"; return true; }); return true; }
set_error_handler('s');
var_dump(strcmp(null, null));
echo "end\n";
