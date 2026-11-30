<?php
// A throwing handler declared with fewer parameters than the four it is given, and a call given
// more arguments than its function names: the trace shows every argument given, and those past
// the parameters live until the call returns.
class D { function __construct(public $n) {} function __destruct() { echo "gone ", $this->n, "\n"; } }
function h2($no, $str) { throw new Exception($str); }
set_error_handler('h2');
function f() { return $u1 . "x"; }
try { f(); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
set_error_handler(function ($no) { throw new Exception("one"); });
try { $x = $u2; } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
set_error_handler(fn() => throw new Exception("none"));
try { $x = $u3; } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
class K { static function h($a, $b, $c) { throw new Exception("three"); } function m() { throw new Exception("m"); } }
set_error_handler('K::h');
try { $x = $u4; } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
set_error_handler([new K, 'm']);
try { $x = [1][2]; } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
restore_error_handler();
function g($a) { throw new Exception("g"); }
try { g(1, [2], "three", new D("arg")); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
unset($e);
function quiet($a) { echo "in quiet\n"; }
quiet(new D("first"), new D("second"), new D("third"));
echo "after quiet\n";
function count_them() { return func_num_args(); }
echo count_them(1, 2, 3), "\n";
set_error_handler('h2');
$x = $u5;
