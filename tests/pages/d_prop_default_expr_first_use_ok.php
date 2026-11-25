<?php
echo "before\n";
class A
{
    public int $x = self::Y;
    const Y = 7;
}
echo "middle\n";
$a = new A;
echo $a->x, "\n";
echo "after\n";
