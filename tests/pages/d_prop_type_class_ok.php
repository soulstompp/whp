<?php
echo "before\n";
class P {}
class Q extends P {}
class A
{
    public P $x;
}
class B extends A
{
    public P $x;
}
echo "after\n";
