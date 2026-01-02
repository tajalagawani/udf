/**
 * Error Handling Middleware
 *
 * Centralized error handling for the Urban Optimizer API.
 */

import { Request, Response, NextFunction } from 'express';
import { logger } from '../utils/logger';
import { ApiResponse, ApiError } from '../types';

export class AppError extends Error {
  statusCode: number;
  code: string;
  details?: unknown;

  constructor(message: string, statusCode: number = 500, code: string = 'INTERNAL_ERROR', details?: unknown) {
    super(message);
    this.statusCode = statusCode;
    this.code = code;
    this.details = details;
    Error.captureStackTrace(this, this.constructor);
  }
}

export class ValidationError extends AppError {
  constructor(message: string, details?: unknown) {
    super(message, 400, 'VALIDATION_ERROR', details);
  }
}

export class NotFoundError extends AppError {
  constructor(message: string = 'Resource not found') {
    super(message, 404, 'NOT_FOUND');
  }
}

export class OptimizationError extends AppError {
  constructor(message: string, details?: unknown) {
    super(message, 500, 'OPTIMIZATION_ERROR', details);
  }
}

export class ParcelError extends AppError {
  constructor(message: string, details?: unknown) {
    super(message, 400, 'PARCEL_ERROR', details);
  }
}

export class ConstraintError extends AppError {
  constructor(message: string, details?: unknown) {
    super(message, 400, 'CONSTRAINT_ERROR', details);
  }
}

export class WasmError extends AppError {
  constructor(message: string, details?: unknown) {
    super(message, 500, 'WASM_ERROR', details);
  }
}

/**
 * Parse WASM error messages into user-friendly errors
 */
export function parseWasmError(error: Error): AppError {
  const msg = error.message;

  // Parcel validation errors
  if (msg.includes('Parcel too small')) {
    return new ParcelError(msg.replace('Optimization failed: ', ''));
  }
  if (msg.includes('Parcel too narrow')) {
    return new ParcelError(msg.replace('Optimization failed: ', ''));
  }
  if (msg.includes('Degenerate polygon')) {
    return new ParcelError(msg.replace('Optimization failed: ', ''));
  }
  if (msg.includes('at least 3 vertices')) {
    return new ParcelError(msg.replace('Optimization failed: ', ''));
  }

  // Constraint errors
  if (msg.includes('Failed to parse input')) {
    const detail = msg.replace('Optimization failed: Failed to parse input: ', '');
    return new ValidationError(`Invalid input format: ${detail}`);
  }

  // Generic WASM errors
  if (msg.includes('unreachable')) {
    return new WasmError('Internal optimization error. Please check your input parameters.');
  }

  return new OptimizationError(msg);
}

export function errorHandler(
  err: Error | AppError,
  req: Request,
  res: Response,
  _next: NextFunction
): void {
  const statusCode = (err as AppError).statusCode || 500;
  const code = (err as AppError).code || 'INTERNAL_ERROR';
  const details = (err as AppError).details;

  // Log error
  logger.error({
    message: err.message,
    code,
    statusCode,
    path: req.path,
    method: req.method,
    stack: err.stack,
    details
  });

  const errorResponse: ApiError = {
    code,
    message: err.message,
    details: process.env.NODE_ENV === 'development' ? details : undefined
  };

  const response: ApiResponse<null> = {
    success: false,
    error: errorResponse,
    meta: {
      executionTime: 0,
      version: '1.0.0',
      timestamp: new Date().toISOString()
    }
  };

  res.status(statusCode).json(response);
}

export function asyncHandler(
  fn: (req: Request, res: Response, next: NextFunction) => Promise<void>
) {
  return (req: Request, res: Response, next: NextFunction) => {
    Promise.resolve(fn(req, res, next)).catch(next);
  };
}
