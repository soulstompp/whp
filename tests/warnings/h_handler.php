<?php
// set_error_handler(): the handler is called with the level, the text, the file and the line,
// whatever error_reporting says and under @; false lets PHP report the message too, any other
// answer takes it; its second argument masks it by level; set_error_handler() gives the handler
// before it, and restore_error_handler() goes back to it.
function h1($no, $str, $file, $line) { echo "h1: $no [$str] $file:$line er=", error_reporting(), "\n"; return true; }
function h2($no, $str) { echo "h2: $no [$str]\n"; return false; }
function h3($no, $str) { echo "h3: $no\n"; }
var_dump(set_error_handler('h1'));
$x = $u1;
var_dump(error_get_last());
$x = @$u2;
trigger_error("tn");
trigger_error("tw", E_USER_WARNING);
var_dump(set_error_handler('h2'));
$x = $u3;
var_dump(error_get_last()['message']);
var_dump(set_error_handler('h3'));
$x = $u4;
var_dump(restore_error_handler());
$x = $u5;
var_dump(restore_error_handler());
$x = $u6;
var_dump(restore_error_handler());
$x = $u7;
var_dump(restore_error_handler());
echo "masks\n";
set_error_handler('h1', E_WARNING);
$x = $u8;
trigger_error("not the handler's", E_USER_NOTICE);
restore_error_handler();
error_reporting(E_ALL & ~E_WARNING);
set_error_handler('h1');
$x = $u9;
error_reporting(E_ALL);
restore_error_handler();
set_error_handler('h1', 0);
$x = $u10;
set_error_handler('h1', "2");
$x = $u11;
trigger_error("masked out", E_USER_DEPRECATED);
set_error_handler('h1', -1);
trigger_error("all", E_USER_DEPRECATED);
set_error_handler('h1', true);
$x = $u12;
echo "null\n";
var_dump(set_error_handler(null));
$x = $u13;
var_dump(get_error_handler());
restore_error_handler();
var_dump(get_error_handler());
echo "named as written\n";
var_dump(set_error_handler('H1'));
var_dump(set_error_handler('\h1'));
var_dump(get_error_handler());
$x = $u14;
echo "user error\n";
trigger_error("ue", E_USER_ERROR);
user_error("ue2", E_USER_ERROR);
echo "after user error\n";
set_error_handler('nope_not_callable');
