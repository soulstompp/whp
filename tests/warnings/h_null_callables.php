<?php
// A null passed to a built-in called by value, by `call_user_func()`, as a first-class callable,
// from a method or a closure, and with named or spread arguments; handlers of each kind.
function h($n, $s, $f, $l) { echo "h $s\n"; return true; }
set_error_handler('h');
$f = 'strlen';
var_dump($f(null));
var_dump(call_user_func('strtoupper', null));
var_dump(call_user_func_array('str_repeat', ["x", null]));
$g = strlen(...);
var_dump($g(null));
class C { function m() { return strlen(null); } static function s() { return trim(null); } }
var_dump((new C)->m(), C::s());
$cl = function () { return ucfirst(null); };
var_dump($cl());
var_dump(str_pad(string: null, length: 3), strlen(...[null]));
class K { function on($n, $s) { echo "K $s\n"; return true; } static function st($n, $s) { echo "st $s\n"; } }
set_error_handler([new K, 'on']);
var_dump(lcfirst(null));
set_error_handler('K::st');
var_dump(rtrim(null));
set_error_handler(fn($n, $s) => print("arrow $s\n"));
var_dump(ltrim(null));
set_error_handler('printf');
var_dump(ucfirst(null));
echo "\n";
function inner($n, $s) { echo "inner\n"; var_dump(strlen(null)); return true; }
set_error_handler('inner');
var_dump(trim(null));
function ht($n, $s, $f, $l) { throw new Exception("t"); }
set_error_handler('ht');
try { call_user_func('strtoupper', null); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
try { $f(null); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
try { (new C)->m(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
echo "end\n";
