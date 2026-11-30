<?php
// A `new` is on the line of the class that follows it: its constructor's frame in a trace, and
// what it throws itself.
class A {
    public function __construct(...$a) {
        echo (new Exception)->getTrace()[0]['line'], "\n";
    }
}
new
    A
    ();
new A(
  1,
  2
);
$x = 'A';
new
  $x
  (1);
new
  A;
$y = [new
  A
  (
  )];
function f($a) { return $a; }
f(new
 A(
 ));
class P { private function __construct() {} }
interface I {}
function t($f) { try { $f(); } catch (Error $e) { echo $e->getMessage(), " ", $e->getLine(), "\n"; } }
t(function() { new
  Nope
  (); });
t(function() { new
  P
  (); });
t(function() { new
  I; });
t(function() { $x = 5; new
  $x; });
t(function() { new
  stdClass
  (
  1
  ); echo "ok\n"; });
class T { function __construct() { throw new Exception("t"); } }
try {
    new
        T
        ();
} catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
