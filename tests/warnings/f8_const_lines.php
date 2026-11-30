<?php
// A class constant split across lines: read on its name's line; where PHP works it out as it
// compiles (its class declared above at the top level, implementing nothing, using no trait,
// its parent known; the constant public and written as a constant; `self` in its own class),
// the instruction it is the last operand of stands on the class's line.
interface I { const K = 1; }
trait T { }
class A { const K = 1; const ARR = [1]; const S = "s"; }
class B extends A { }
class C implements I { }
class D { use T; const K = 1; }
enum En { const K = 1; case X; }
final class G { final public const int K = 1; }
function u($n, $f) { try { $f(); } catch (Throwable $e) { echo $n, " ", get_class($e), ": ", $e->getMessage(), " @", $e->getLine(), "\n"; } }
u("A", fn() => [] + A
  ::
  K);
u("B", fn() => [] + B
  ::
  K);
u("C", fn() => [] + C
  ::
  K);
u("I", fn() => [] + I
  ::
  K);
u("D", fn() => [] + D
  ::
  K);
u("Enum", fn() => [] + En
  ::
  K);
u("G", fn() => [] + G
  ::
  K);
u("ARR", fn() => 1 + A
  ::
  ARR);
u("lower", fn() => [] + a
  ::
  K);
u("Later", fn() => [] + Later
  ::
  K);
u("nope", fn() => A::
  NOPE);
u("nope2", fn() => A
  ::
  NOPE);
u("missing", fn() => Missing::
  NOPE);
u("dyn", fn() => A::{
  'NO' . 'PE'
  });
u("strlen", fn() => strlen(A
  ::
  ARR));
u("cast", fn() => (string) A
  ::
  ARR);
u("neg", fn() => -A
  ::
  ARR);
$x = [];
u("key", fn() => $x[A
  ::
  ARR]);
echo A
  ::
  ARR, "\n";
class Later { const K = 1; }
class M { const K = 1; function f() { return [] + self
  ::
  K; } function g() { return [] + static
  ::
  K; } }
u("self", fn() => (new M)->f());
u("static", fn() => (new M)->g());
