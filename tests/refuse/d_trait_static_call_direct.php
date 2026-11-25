<?php
echo "before\n";
trait T
{
    static function sm() { return "sm"; }
}
echo T::sm(), "\n"; // refused here
echo "after\n";
