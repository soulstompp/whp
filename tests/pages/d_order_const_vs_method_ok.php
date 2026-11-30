<?php
echo "before\n";
class A
{
    const X = 1;
    public function m() {}
}
class B extends A
{
    public function m($a = 0) {}
    public const X = 2;
}
echo "after\n";
