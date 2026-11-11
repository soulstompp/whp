<?php
function k() { $GLOBALS['5'] = "five"; $GLOBALS[6] = "six"; $GLOBALS[true] = "t"; } k();
echo $GLOBALS['5'], $GLOBALS[6], $GLOBALS['1'], "\n";
function sp() { $GLOBALS['a b'] = 1; return $GLOBALS['a b']; } echo sp(), "\n";
function nul() { $GLOBALS['n'] = null; return isset($GLOBALS['n']) ? "set" : "null"; } echo nul(), "\n";
function emp() { return empty($GLOBALS['zz']) ? "empty" : "full"; } echo emp(), "\n";
$arr = [1, 2]; function el() { return $GLOBALS['arr'][1]; } echo el(), "\n";
function wr() { $GLOBALS['arr'][0] = 'w'; } wr(); echo $arr[0], "\n";
function unel() { unset($GLOBALS['arr'][1]); } unel(); echo count($arr), "\n";
function refel() { $r = &$GLOBALS['arr'][0]; $r = 'r'; } refel(); echo $arr[0], "\n";
function passg() { up($GLOBALS['cnt']); } function up(&$x) { $x++; } $cnt = 1; passg(); echo $cnt, "\n";
function fe() { foreach ($GLOBALS['arr'] as &$v) { $v .= '!'; } } fe(); echo implode(",", $arr), "\n";
