<?php
echo "before\n";
trait T
{
    const X = 1;
}
class C // refused here
{
    use T;
    const X = 2;
}
echo "after\n";
