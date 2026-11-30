<?php
class C
{
    public $d;
    function errorHandle()
    {
        unset($this->a);
    }
}
$c = new C;
$c->d += 5;
var_dump($c->d);
set_error_handler([$c, 'errorHandle']);
$c->a += 5; // refused here
var_dump($c->a);
