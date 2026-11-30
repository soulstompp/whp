<?php
// The handlers stack: each set_error_handler() keeps the one before with its levels, and each
// restore_error_handler() takes the last kept back, true even with none kept. While a handler
// runs none is set; it is set again after, unless it set another.
function a($n, $s) { echo "a $s\n"; return true; }
function b($n, $s) { echo "b $s\n"; return true; }
for ($i = 0; $i < 3; $i++) var_dump(restore_error_handler());
set_error_handler('a');
set_error_handler('b');
set_error_handler('a');
$x = $u1;
restore_error_handler();
$x = $u2;
restore_error_handler();
$x = $u3;
restore_error_handler();
$x = $u4;
restore_error_handler();
$x = $u5;
var_dump(get_error_handler());
function deep() { set_error_handler('b'); }
deep();
$x = $u6;
restore_error_handler();
echo "--- set inside\n";
function g($no, $s) { echo "g: [$s]\n"; return false; }
function k($no, $s) { echo "k: [$s]\n"; var_dump(get_error_handler()); var_dump(set_error_handler('g')); return true; }
set_error_handler('k');
$x = $u7;
$x = $u8;
var_dump(get_error_handler());
restore_error_handler();
var_dump(get_error_handler());
restore_error_handler();
var_dump(get_error_handler());
echo "--- restored inside\n";
function r($no, $s) { echo "r: [$s]\n"; var_dump(restore_error_handler()); return true; }
set_error_handler('g');
set_error_handler('r');
$x = $u9;
$x = $u10;
var_dump(get_error_handler());
restore_error_handler();
restore_error_handler();
echo "--- restored inside, none kept\n";
function k2($no, $s) { echo "k2: [$s]\n"; var_dump(restore_error_handler()); return true; }
set_error_handler('k2');
$x = $u11;
var_dump(get_error_handler());
$x = $u12;
var_dump(restore_error_handler());
var_dump(get_error_handler());
$x = $u13;
echo "--- null inside\n";
function n($no, $s) { echo "n [$s]\n"; var_dump(set_error_handler(null)); var_dump(get_error_handler()); return true; }
set_error_handler('n');
$x = $u14;
var_dump(get_error_handler());
$x = $u15;
echo "end\n";
