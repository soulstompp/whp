<?php
// A null a built-in's scalar parameter is passed: the handler is called before the built-in
// runs, whatever it returns, and the built-in runs with null taken as "", 0, 0.0 or false.
function t($n, $s, $f, $l) { echo "t $n $s $l\n"; return true; }
function fa($n, $s, $f, $l) { echo "fa $s\n"; return false; }
function no($n, $s, $f, $l) { echo "no $s\n"; }
set_error_handler('t');
var_dump(strlen(null));
echo "x\n";
var_dump(str_repeat("ab", null), substr("abc", null, 2), sqrt(null), in_array(1, [1], null));
var_dump(abs(null), json_encode(1, null), explode(",", null), array_slice([1], null));
set_error_handler('fa');
var_dump(strlen(null));
set_error_handler('no');
var_dump(strtoupper(null));
$e = error_get_last(); unset($e['file']); var_dump($e);
echo "a" . strlen(null) . "b\n";
$a = [strlen(null), strtoupper(null)];
var_dump($a, strlen(strtoupper(null)));
for ($i = 0; $i < 2; $i++) { echo trim(null), "ran $i\n"; }
echo "end\n";
