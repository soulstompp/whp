<?php
echo "before\n";
class A {}
class C // refused here
{
    use A;
}
echo "after\n";
