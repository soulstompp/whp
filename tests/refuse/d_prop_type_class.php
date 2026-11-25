<?php
echo "before\n";
class P {}
class Q extends P {}
class A
{
    public P $x;
}
class B extends A // refused here
{
    public Q $x;
}
echo "after\n";
