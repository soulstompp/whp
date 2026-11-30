<?php
echo "before\n";
class A
{
}
readonly class B extends A // refused here
{
}
echo "after\n";
