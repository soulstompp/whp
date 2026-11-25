<?php
echo "before\n";
trait T1
{
    public $x = 1;
}
trait T2
{
    public $x = 1;
}
class C
{
    use T1, T2;
}
echo (new C)->x, "\n";
echo "after\n";
