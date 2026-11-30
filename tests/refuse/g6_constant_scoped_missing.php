<?php
class A
{
    const X = 'x';
    static function t()
    {
        var_dump(constant('static::X'));
        var_dump(constant('static::Q')); // refused here
    }
}
A::t();
