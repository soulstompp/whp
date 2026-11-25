<?php
echo "before\n";
trait T
{
    static function sm() { return "sm"; }
}
class C
{
    use T;
}
echo C::sm(), "\n";
echo "after\n";
