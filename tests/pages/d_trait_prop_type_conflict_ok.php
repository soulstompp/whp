<?php
echo "before\n";
trait T
{
    public int $x = 1;
}
class C
{
    use T;
    public int $x = 1;
}
echo "after\n";
