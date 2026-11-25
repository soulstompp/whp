<?php
echo "before\n";
abstract class A { abstract function m(); }
function f()
{
    class C extends A // refused here
    {
    }
}
echo "middle\n";
f();
echo "after\n";
