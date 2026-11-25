<?php
echo "before\n";
trait T
{
    protected $x = 1;
}
class C
{
    use T;
    protected $x = 1;
}
echo "after\n";
