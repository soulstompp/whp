<?php
echo "before\n";
trait T
{
    public $x;
}
enum E // refused here
{
    use T;
    case A;
}
echo "after\n";
