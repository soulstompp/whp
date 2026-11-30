<?php
echo "before\n";
enum E
{
    case A;
}
class C extends E // refused here
{
}
echo "after\n";
