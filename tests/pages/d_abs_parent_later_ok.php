<?php
echo "before\n";
class C extends A
{
    function m() {}
}
echo "middle\n";
abstract class A { abstract function m(); }
echo "after\n";
