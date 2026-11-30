<?php
echo "before\n";
class C extends A // refused here
{
}
echo "middle\n";
abstract class A { abstract function m(); }
echo "after\n";
