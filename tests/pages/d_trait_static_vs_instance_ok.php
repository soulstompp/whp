<?php
echo "before\n";
trait T
{
    public $s = 1;
}
class C
{
    use T;
    public $s = 1;
}
echo "after\n";
