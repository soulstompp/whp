<?php
// A write through steps on different lines: each step before the last is taken on its own
// line, which its messages and its throws name; a compound assignment's and an increment's
// steps, the last among them, on theirs.
$a = false;
$a
  [0]
  [1] = 5;
$b = false;
$b[
  'x'
]['y'] = 1;
$e = false;
$e
  [0][]
  = 3;
$f = false;
$f[0]
  ['k'] .= "s";
$g = [false];
$g
  [0]
  [1] = 2;
$i = false;
$i
  [0]
  [1]
  ++;
$j = false;
$j
  [0]
  [1]
  ??= 4;
function r(&$x) { $x = 1; }
$k = false;
r($k
  [0]
  [1]);
$m = false;
$m
  [0]
  [1]
  [2] = 1;
$o = new stdClass;
$o->a = false;
$o
  ->a
  [1] = 2;
$p = false;
$q = &$p
  [0]
  [1];
$s = false;
$s[0][1]
  ++;
$t = false;
$t[0]['k']
  .= "s";
$d = "";
try {
    $d
      [0]
      [1] = 2;
} catch (Error $x) { echo $x->getMessage(), " ", $x->getLine(), "\n"; }
try {
    $d
      [0]
      [] = 2;
} catch (Error $x) { echo $x->getMessage(), " ", $x->getLine(), "\n"; }
echo "done\n";
