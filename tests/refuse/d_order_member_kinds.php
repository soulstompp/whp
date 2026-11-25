<?php
echo "before\n";
class A
{
    const X = 1;
    public $p;
    public function m() {}
}
class B extends A // refused here
{
    public function m($a) {}
    protected $p;
    protected const X = 2;
}
echo "after\n";
