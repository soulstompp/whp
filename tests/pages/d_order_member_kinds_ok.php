<?php
echo "before\n";
class A
{
    const X = 1;
    public $p;
    public function m() {}
}
class B extends A
{
    public function m($a = 0) {}
    public $p;
    public const X = 2;
}
echo "after\n";
