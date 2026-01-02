/**
 * Express Server Configuration
 */

import express, { Application, Request, Response, NextFunction } from 'express';
import cors from 'cors';
import helmet from 'helmet';
import { OptimizationRouter } from './routes/optimize';
import { AnalysisRouter } from './routes/analyze';
import { LibraryRouter } from './routes/library';
import { errorHandler } from './middleware/error';
import { logger } from './utils/logger';
import { OptimizerService } from './services/optimizer.service';

export class UrbanOptimizerServer {
  private app: Application;
  private port: number;
  private optimizerService: OptimizerService;

  constructor(port: number = 3000) {
    this.app = express();
    this.port = port;
    this.optimizerService = new OptimizerService();
    this.setupMiddleware();
    this.setupRoutes();
    this.setupErrorHandling();
  }

  private setupMiddleware(): void {
    // Security middleware
    this.app.use(helmet());
    this.app.use(cors({
      origin: process.env.CORS_ORIGINS?.split(',') || '*',
      methods: ['GET', 'POST', 'OPTIONS'],
      allowedHeaders: ['Content-Type', 'Authorization']
    }));

    // Body parsing
    this.app.use(express.json({ limit: '10mb' }));
    this.app.use(express.urlencoded({ extended: true }));

    // Request logging
    this.app.use((req: Request, res: Response, next: NextFunction) => {
      const start = Date.now();
      res.on('finish', () => {
        const duration = Date.now() - start;
        logger.info({
          method: req.method,
          path: req.path,
          status: res.statusCode,
          duration: `${duration}ms`
        });
      });
      next();
    });
  }

  private setupRoutes(): void {
    // Health check
    this.app.get('/health', (req: Request, res: Response) => {
      res.json({
        status: 'healthy',
        version: '1.0.0',
        uptime: process.uptime(),
        timestamp: new Date().toISOString()
      });
    });

    // API routes
    this.app.use('/api/v1/optimize', OptimizationRouter(this.optimizerService));
    this.app.use('/api/v1/analyze', AnalysisRouter(this.optimizerService));
    this.app.use('/api/v1/libraries', LibraryRouter(this.optimizerService));

    // 404 handler
    this.app.use((req: Request, res: Response) => {
      res.status(404).json({
        error: 'Not Found',
        message: `Route ${req.method} ${req.path} not found`
      });
    });
  }

  private setupErrorHandling(): void {
    this.app.use(errorHandler);
  }

  async start(): Promise<void> {
    // Initialize optimizer service
    await this.optimizerService.initialize();

    return new Promise((resolve) => {
      this.app.listen(this.port, () => {
        logger.info(`Urban Optimizer API running on port ${this.port}`);
        resolve();
      });
    });
  }

  getApp(): Application {
    return this.app;
  }
}
