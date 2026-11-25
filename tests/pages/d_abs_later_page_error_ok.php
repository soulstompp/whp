<?php
echo "before\n";
abstract class A { abstract function m(); }
class C extends A
{
    function m() {}
}
echo "after\n";
