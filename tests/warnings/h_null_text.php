<?php
// A null beside an object a built-in takes as a string: PHP deprecates the null and calls the
// object's `__toString` in the arguments' order, reported or handled alike.
class T { function __toString(): string { echo "[ts]"; return "a"; } }
var_dump(str_contains(null, new T));
var_dump(str_contains(new T, null));
function h($n, $s, $f, $l) { echo "h $s\n"; return true; }
set_error_handler('h');
var_dump(str_contains(null, new T));
var_dump(str_contains(new T, null));
var_dump(round(null, 0, RoundingMode::HalfAwayFromZero));
var_dump(str_pad(null, 3, new T));
var_dump(str_pad(new T, 3, null));
echo "end\n";
