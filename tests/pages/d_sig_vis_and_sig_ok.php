<?php
echo "before\n";
class A
{
    public function m($a) {}
}
class B extends A
{
    public function m($a, $b = 1) {}
}
echo "after\n";
