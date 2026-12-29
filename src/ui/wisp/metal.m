// The Guide shares straight BGRA with GPUI. Still artwork can request a CPU copy.
#import <CoreVideo/CoreVideo.h>
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <time.h>

// Process CPU time across all threads, sampled by the visual-tests build.
double hp_cpu_seconds(void) { return (double)clock() / CLOCKS_PER_SEC; }

@interface CompanionRenderer : NSObject
@property id<MTLDevice> device;
@property id<MTLCommandQueue> queue;
@property id<MTLCommandBuffer> pending;
@property id<MTLRenderPipelineState> solid, sphere, glass;
@property id<MTLDepthStencilState> depth;
@property id<MTLTexture> color, z, lighting, output;
@property id<MTLComputePipelineState> light, resolve;
@property id<MTLBuffer> vertices, indices;
// ARC holds the CoreVideo objects across the one-frame producer pipeline.
@property (nonatomic, strong) id pool, cache, frame, binding;
@property NSUInteger poolSide;
@end
@implementation CompanionRenderer
@end

static id<MTLRenderPipelineState> pipeline(id<MTLDevice> device, id<MTLLibrary> lib,
                                           NSString *vertex, NSString *fragment, BOOL glass) {
    MTLRenderPipelineDescriptor *d = [MTLRenderPipelineDescriptor new];
    d.vertexFunction = [lib newFunctionWithName:vertex];
    d.fragmentFunction = [lib newFunctionWithName:fragment];
    if (!d.vertexFunction || !d.fragmentFunction) return nil;
    d.depthAttachmentPixelFormat = MTLPixelFormatDepth32Float;
    MTLRenderPipelineColorAttachmentDescriptor *a = d.colorAttachments[0];
    a.pixelFormat = MTLPixelFormatBGRA8Unorm;
    if (glass) {
        a.blendingEnabled = YES;
        a.sourceRGBBlendFactor = MTLBlendFactorOne;
        a.destinationRGBBlendFactor = MTLBlendFactorOneMinusSourceAlpha;
        a.sourceAlphaBlendFactor = MTLBlendFactorZero;
        a.destinationAlphaBlendFactor = MTLBlendFactorOne;
    }
    NSError *error = nil;
    id<MTLRenderPipelineState> result = [device newRenderPipelineStateWithDescriptor:d error:&error];
    if (!result) NSLog(@"Companion pipeline: %@", error);
    return result;
}

void *hp_create(const char *src, size_t length) {
    @autoreleasepool {
        CompanionRenderer *r = [CompanionRenderer new];
        r.device = MTLCreateSystemDefaultDevice();
        r.queue = [r.device newCommandQueue];
        if (!r.queue) return NULL;
        NSError *error = nil;
        NSString *source = [[NSString alloc] initWithBytes:src length:length encoding:NSUTF8StringEncoding];
        id<MTLLibrary> lib = [r.device newLibraryWithSource:source options:nil error:&error];
        if (!lib) { NSLog(@"Companion shaders: %@", error); return NULL; }
        r.solid = pipeline(r.device, lib, @"meshVertex", @"material", NO);
        r.sphere = pipeline(r.device, lib, @"visorVertex", @"sphere", NO);
        r.glass = pipeline(r.device, lib, @"visorVertex", @"reflection", YES);
        id<MTLFunction> light = [lib newFunctionWithName:@"lighting"];
        if (!light) return NULL;
        r.light = [r.device newComputePipelineStateWithFunction:light error:&error];
        if (!r.light) { NSLog(@"Companion lighting: %@", error); return NULL; }
        id<MTLFunction> resolve = [lib newFunctionWithName:@"resolve"];
        if (!resolve) return NULL;
        r.resolve = [r.device newComputePipelineStateWithFunction:resolve error:&error];
        if (!r.resolve) { NSLog(@"Companion resolve: %@", error); return NULL; }
        MTLDepthStencilDescriptor *depth = [MTLDepthStencilDescriptor new];
        depth.depthCompareFunction = MTLCompareFunctionGreaterEqual;
        depth.depthWriteEnabled = YES;
        r.depth = [r.device newDepthStencilStateWithDescriptor:depth];
        if (!r.solid || !r.sphere || !r.glass || !r.depth) return NULL;
        return (__bridge_retained void *)r;
    }
}

void hp_destroy(void *ptr) {
    CompanionRenderer *r = CFBridgingRelease(ptr);
    [r.pending waitUntilCompleted];
}

static id<MTLTexture> target(id<MTLDevice> device, NSUInteger side, MTLPixelFormat format, BOOL output) {
    MTLTextureDescriptor *d = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:
        format
        width:side height:side mipmapped:NO];
    d.storageMode = output ? MTLStorageModeShared : MTLStorageModePrivate;
    d.usage = output ? MTLTextureUsageShaderWrite : (MTLTextureUsageRenderTarget | MTLTextureUsageShaderRead);
    return [device newTextureWithDescriptor:d];
}

// Each frame gets a distinct buffer until GPUI and both command queues
// have finished with it. The pool recycles storage only after the last release.
static bool surfaceTarget(CompanionRenderer *r, size_t side) {
    if (!r.cache) {
        CVMetalTextureCacheRef cache = NULL;
        NSDictionary *usage = @{(__bridge NSString *)kCVMetalTextureUsage: @(MTLTextureUsageShaderWrite)};
        if (CVMetalTextureCacheCreate(NULL, NULL, r.device, (__bridge CFDictionaryRef)usage, &cache)) return false;
        r.cache = CFBridgingRelease(cache);
    }
    if (r.poolSide != side) {
        CVPixelBufferPoolRef pool = NULL;
        NSDictionary *attributes = @{
            (__bridge NSString *)kCVPixelBufferWidthKey: @(side),
            (__bridge NSString *)kCVPixelBufferHeightKey: @(side),
            (__bridge NSString *)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_32BGRA),
            (__bridge NSString *)kCVPixelBufferMetalCompatibilityKey: @YES,
            (__bridge NSString *)kCVPixelBufferIOSurfacePropertiesKey: @{},
        };
        if (CVPixelBufferPoolCreate(NULL, NULL, (__bridge CFDictionaryRef)attributes, &pool)) return false;
        r.pool = CFBridgingRelease(pool);
        r.poolSide = side;
    }
    CVPixelBufferRef frame = NULL;
    CVMetalTextureRef binding = NULL;
    if (CVPixelBufferPoolCreatePixelBuffer(NULL, (__bridge CVPixelBufferPoolRef)r.pool, &frame)) return false;
    r.frame = CFBridgingRelease(frame);
    if (CVMetalTextureCacheCreateTextureFromImage(NULL, (__bridge CVMetalTextureCacheRef)r.cache,
            frame, NULL, MTLPixelFormatBGRA8Unorm, side, side, 0, &binding)) return false;
    r.binding = CFBridgingRelease(binding);
    r.output = CVMetalTextureGetTexture(binding);
    return r.output != nil;
}

bool hp_draw(void *ptr, size_t side, const void *uniforms, size_t uniformBytes,
             const void *vertices, size_t bytes, const uint32_t *indices, size_t count, void *out, CVPixelBufferRef *surface, bool stream) {
    @autoreleasepool {
        CompanionRenderer *r = (__bridge CompanionRenderer *)ptr;
        // Consume the last pose before recycling its attachments and input buffers.
        // Only continuous animation can tolerate one frame of latency.
        bool ready = stream && r.pending && r.output.width == side && (surface != NULL) == (r.frame != nil);
        if (r.pending) {
            if (r.pending.status != MTLCommandBufferStatusCompleted) [r.pending waitUntilCompleted];
            if (r.pending.status != MTLCommandBufferStatusCompleted) return false;
            r.pending = nil;
        }
        id previous = ready ? r.frame : nil;
        if (ready && !surface) [r.output getBytes:out bytesPerRow:side*4 fromRegion:MTLRegionMake2D(0,0,side,side) mipmapLevel:0];
        if (r.lighting.width != side) {
            r.color = target(r.device, side*2, MTLPixelFormatBGRA8Unorm, NO);
            r.z = target(r.device, side*2, MTLPixelFormatDepth32Float, NO);
            MTLTextureDescriptor *map = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:
                MTLPixelFormatRGBA8Unorm width:side height:side mipmapped:NO];
            map.storageMode = MTLStorageModePrivate;
            map.usage = MTLTextureUsageShaderRead | MTLTextureUsageShaderWrite;
            r.lighting = [r.device newTextureWithDescriptor:map];
        }
        if (surface) {
            if (!surfaceTarget(r, side)) return false;
        } else if (r.frame || r.output.width != side) {
            r.binding = nil;
            r.frame = nil;
            r.output = target(r.device, side, MTLPixelFormatBGRA8Unorm, YES);
        }
        if (!r.color || !r.z || !r.lighting || !r.output) return false;
        if (count) {
            if (r.vertices.length < bytes)
                r.vertices = [r.device newBufferWithLength:bytes options:MTLResourceStorageModeShared];
            if (r.indices.length < count * 4) {
                if (!indices) return false;
                r.indices = [r.device newBufferWithLength:count * 4 options:MTLResourceStorageModeShared];
            }
            if (!r.vertices || !r.indices) return false;
            memcpy(r.vertices.contents, vertices, bytes);
            if (indices) memcpy(r.indices.contents, indices, count * 4);
        }

        MTLRenderPassDescriptor *pass = [MTLRenderPassDescriptor renderPassDescriptor];
        pass.colorAttachments[0].texture = r.color;
        pass.colorAttachments[0].loadAction = MTLLoadActionClear;
        pass.colorAttachments[0].clearColor = MTLClearColorMake(0,0,0,0);
        pass.colorAttachments[0].storeAction = MTLStoreActionStore;
        pass.depthAttachment.texture = r.z;
        pass.depthAttachment.loadAction = MTLLoadActionClear;
        pass.depthAttachment.clearDepth = 0;
        pass.depthAttachment.storeAction = MTLStoreActionStore;
        id<MTLCommandBuffer> command = [r.queue commandBuffer];
        id<MTLRenderCommandEncoder> e = [command renderCommandEncoderWithDescriptor:pass];
        if (!e) return false;
        [e setDepthStencilState:r.depth];
        [e setVertexBytes:uniforms length:uniformBytes atIndex:1];
        [e setFragmentBytes:uniforms length:uniformBytes atIndex:1];
        if (count) {
            [e setRenderPipelineState:r.solid];
            [e setVertexBuffer:r.vertices offset:0 atIndex:0];
            [e drawIndexedPrimitives:MTLPrimitiveTypeTriangle indexCount:count
                indexType:MTLIndexTypeUInt32 indexBuffer:r.indices indexBufferOffset:0];
        }
        const float *params = uniforms;
        // Rear visor wall, face, then transparent front. Each writes sphere depth.
        for (uint32_t layer = 0; layer < 3; ++layer) {
            if (params[layer == 1 ? 7 : 3] <= 0) continue;
            [e setRenderPipelineState:layer == 2 ? r.glass : r.sphere];
            [e setVertexBytes:&layer length:4 atIndex:2];
            [e setFragmentBytes:&layer length:4 atIndex:2];
            [e drawPrimitives:MTLPrimitiveTypeTriangleStrip vertexStart:0 vertexCount:4];
        }
        [e endEncoding];
        id<MTLComputeCommandEncoder> resolve = [command computeCommandEncoder];
        if (!resolve) return false;
        MTLSize groups = MTLSizeMake((side+7)/8, (side+7)/8, 1);
        MTLSize threads = MTLSizeMake(8, 8, 1);
        [resolve setComputePipelineState:r.light];
        [resolve setTexture:r.color atIndex:0];
        [resolve setTexture:r.z atIndex:1];
        [resolve setTexture:r.lighting atIndex:2];
        [resolve dispatchThreadgroups:groups threadsPerThreadgroup:threads];
        [resolve memoryBarrierWithScope:MTLBarrierScopeTextures];
        [resolve setComputePipelineState:r.resolve];
        [resolve setTexture:r.lighting atIndex:1];
        [resolve setTexture:r.output atIndex:2];
        [resolve dispatchThreadgroups:groups threadsPerThreadgroup:threads];
        [resolve endEncoding];
        [command commit];
        if (stream) r.pending = command;
        if (!ready) {
            [command waitUntilCompleted];
            if (command.status != MTLCommandBufferStatusCompleted) return false;
            if (!surface) [r.output getBytes:out bytesPerRow:side*4 fromRegion:MTLRegionMake2D(0,0,side,side) mipmapLevel:0];
        }
        if (surface) *surface = (CVPixelBufferRef)CFBridgingRetain(ready ? previous : r.frame);
        return true;
    }
}
