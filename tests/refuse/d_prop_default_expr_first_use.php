<?php
echo "before\n";
class A
{
    public int $x = self::Y;
    const Y = "a";
}
echo "middle\n";
$a = new A;
echo "after\n";
