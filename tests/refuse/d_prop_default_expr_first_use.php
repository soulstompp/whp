<?php
echo "before\n";
class A
{
    public int $x = self::Y;
    const Y = "a";
}
echo "middle\n";
$a = new A; // refused here
echo "after\n";
