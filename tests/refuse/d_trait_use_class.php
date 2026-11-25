<?php
echo "before\n";
class A {}
class C
{
    use A;
}
echo "after\n";
