/**
 * Urban Development Optimization Engine - API Entry Point
 */

import { UrbanOptimizerServer } from './server';
import { logger } from './utils/logger';

const PORT = parseInt(process.env.PORT || '3000', 10);

async function main() {
  try {
    const server = new UrbanOptimizerServer(PORT);
    await server.start();
  } catch (error) {
    logger.error('Failed to start server', error);
    process.exit(1);
  }
}

main();

export * from './types';
export * from './services/optimizer.service';
export * from './services/schema.service';
