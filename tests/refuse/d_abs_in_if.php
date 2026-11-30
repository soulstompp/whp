<?php
echo "before\n";
abstract class A { abstract function m(); }
if (true) {
    class C extends A // refused here
    {
    }
}
echo "after\n";
