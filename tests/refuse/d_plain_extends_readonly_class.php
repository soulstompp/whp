<?php
echo "before\n";
readonly class A
{
}
class B extends A // refused here
{
}
echo "after\n";
