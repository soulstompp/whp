<?php
echo "before\n";
interface I {}
class C
{
    use I;
}
echo "after\n";
