<?php
class A { function m(int $x) {} }
class B extends A {
  function m( // refused here
    string $x
  ) {}
}
echo "ran\n";
