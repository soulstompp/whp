<?php
echo "before\n";
abstract class A { abstract function m(); }
function f()
{
    class C extends A
    {
        function m() {}
    }
}
echo "middle\n";
f();
echo "after\n";
