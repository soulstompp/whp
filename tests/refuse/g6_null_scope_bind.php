<?php
class A
{
    private $x = 1;
    public function get()
    {
        return function () {
            return ++$this->x;
        };
    }
}
class B extends A
{
}
$c = (new A)->get();
var_dump($c());
$d = $c->bindTo(new B, NULL); // refused here
var_dump($d());
