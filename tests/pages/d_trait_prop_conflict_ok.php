<?php
echo "before\n";
trait T
{
    public $x = 1;
}
class C
{
    use T;
    public $x = 1;
}
echo (new C)->x, "\n";
echo "after\n";
