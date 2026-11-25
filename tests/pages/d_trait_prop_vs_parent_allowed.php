<?php
echo "before\n";
trait T
{
    public $x = 1;
}
class P
{
    public $x = 2;
}
class C extends P
{
    use T;
}
echo (new C)->x, "\n";
echo "after\n";
