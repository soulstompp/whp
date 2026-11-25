<?php
echo "before\n";
trait T
{
    const X = 1;
}
class C
{
    use T;
    const X = 1;
}
echo C::X, "\n";
echo "after\n";
