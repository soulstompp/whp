<?php
echo "before\n";
interface I { function m(); }
class C implements I
{
    function m() {}
}
abstract class A { abstract function m(); }
class D extends A
{
    function m() {}
}
echo "after\n";
