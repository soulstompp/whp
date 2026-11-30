<?php
// A generator spread: a key written as a whole decimal int goes by position.
function g() { yield '100' => 'first'; yield '101' => 'second'; yield '102' => 'third'; yield 'named' => 'fourth'; }
function test($x = null, $y = null, ...$z) { var_dump($x, $y, $z); }
test(...g());
function h() { yield 5 => 'a'; yield '-3' => 'b'; yield '07' => 'c'; }
try { test(...h()); } catch (Error $e) { echo $e->getMessage(), "\n"; }
function k() { yield 'a' => 1; yield '0' => 2; }
try { test(...k()); } catch (Error $e) { echo $e->getMessage(), "\n"; }
