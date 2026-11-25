<?php
echo "before\n";
trait A {}
class C
{
    use A;
}
echo "after\n";
