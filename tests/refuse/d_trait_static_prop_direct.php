<?php
echo "before\n";
trait T
{
    public static $s = 1;
}
echo T::$s, "\n"; // refused here
echo "after\n";
