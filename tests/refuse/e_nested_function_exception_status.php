<?php
function a() { b(); }
function b() { c(); }
function c() { throw new Error("plain Error class"); }
a();
