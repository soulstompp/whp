<?php
echo "before\n";
abstract class A { abstract function m(); }
if (false) {
    class C extends A
    {
    }
}
echo "after\n";
