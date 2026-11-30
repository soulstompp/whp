<?php
function gen()
{
    try {
        throw new Exception(1);
    } finally {
        try {
            yield;
        } finally {
            echo "closing\n";
        }
    }
}
function plain()
{
    try {
        yield;
    } finally {
        echo "plain closing\n";
    }
}
plain()->rewind();
try {
    gen()->rewind(); // refused here
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
