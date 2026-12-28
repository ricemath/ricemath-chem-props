<?php

declare(strict_types=1);

namespace RiceMath\ChemProps;

/** The kind of a failure. The first five cases are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case LibraryNotFound = 100;
    case BadArray = 101;
}
