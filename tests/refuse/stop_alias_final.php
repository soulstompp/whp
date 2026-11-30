<?php
trait T { function m() { return "t"; } }
class A { use T { m as final; } }
echo "before\n";
class B extends A {
    function m() { return "b"; }
}
echo "after\n";
