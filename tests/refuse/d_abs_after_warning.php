<?php
echo "before\n";
class W
{
    final private function p() {} // refused here
}
abstract class A { abstract function m(); }
class C extends A
{
}
echo "after\n";
