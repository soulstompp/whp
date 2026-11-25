<?php
echo "before\n";
interface I { function m(); }
class C implements I
{
}
abstract class A { abstract function m(); }
class D extends A // refused here
{
}
echo "after\n";
