<?php
echo "a\n";
class C
{
    public $a = 1;
    public function __sleep() // refused here
    {
        return ['a'];
    }
}
echo serialize(new C), "\n";
