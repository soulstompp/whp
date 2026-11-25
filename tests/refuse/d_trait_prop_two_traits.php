<?php
echo "before\n";
trait T1
{
    public $x = 1;
}
trait T2
{
    public $x = 2;
}
class C // refused here
{
    use T1, T2;
}
echo "after\n";
