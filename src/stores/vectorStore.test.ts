import { beforeEach, describe, expect, it, vi } from "vitest";

import { buildVectorFixtureDocument } from "../features/vectorization/vectorFixture";
import { createDefaultSettings } from "../domain/imageSettings";
import type { ImageSourceInfo } from "../types/image";
import type {
  VectorDocument,
  VectorEnvelope,
  VectorInputInfo,
  VectorizeResult,
} from "../types/vector";

const {
  inspectMock,
  vectorizeMock,
  getMock,
  applyMock,
  undoMock,
  redoMock,
  releaseMock,
} = vi.hoisted(() => ({
  inspectMock: vi.fn(),
  vectorizeMock: vi.fn(),
  getMock: vi.fn(),
  applyMock: vi.fn(),
  undoMock: vi.fn(),
  redoMock: vi.fn(),
  releaseMock: vi.fn(),
}));

vi.mock("../services/vectorService", () => {
  class VectorServiceError extends Error {
    readonly code: string;
    constructor(error: { code: string; message: string }) {
      super(error.message);
      this.name = "VectorServiceError";
      this.code = error.code;
    }
  }
  return {
    VectorServiceError,
    inspectVectorInput: inspectMock,
    vectorizeImage: vectorizeMock,
    getVectorDocument: getMock,
    applyVectorEdit: applyMock,
    undoVectorEdit: undoMock,
    redoVectorEdit: redoMock,
    releaseVectorDocument: releaseMock,
  };
});

import { VectorServiceError } from "../services/vectorService";
import { useProjectStore } from "./projectStore";
import { designSignature, useVectorStore } from "./vectorStore";

const source: ImageSourceInfo = {
  sourceId: "img-1",
  fileName: "logo.png",
  width: 200,
  height: 100,
  format: "png",
  hasAlphaChannel: true,
  hasTransparentPixels: true,
  fileSizeBytes: 4096,
  previewWidth: 200,
  previewHeight: 100,
};

const PROJECT_SIGNATURE = designSignature("hoop-100x100", {
  widthMm: 100,
  heightMm: 50,
});

function documentCopy(revision = 0): VectorDocument {
  const document = buildVectorFixtureDocument();
  document.revision = revision;
  return document;
}

function envelope(overrides: Partial<VectorEnvelope> = {}): VectorEnvelope {
  return {
    sourceId: "img-1",
    document: documentCopy(),
    stale: false,
    canUndo: false,
    canRedo: false,
    rasterRevision: 4,
    ...overrides,
  };
}

function inputInfo(overrides: Partial<VectorInputInfo> = {}): VectorInputInfo {
  return {
    ready: true,
    blockers: [],
    rasterRevision: 4,
    rasterWidth: 200,
    rasterHeight: 100,
    paletteColorCount: 2,
    hasTransparency: true,
    partialAlphaPixels: 0,
    fullyTransparentPixels: 4000,
    ...overrides,
  };
}

function resetStores() {
  useProjectStore.setState({
    source,
    selectedHoopId: "hoop-100x100",
    designSize: { widthMm: 100, heightMm: 50 },
    settings: createDefaultSettings(),
    preview: {
      revision: 4,
      palette: [],
      colorCount: 0,
      hasTransparency: true,
      previewWidth: 200,
      previewHeight: 100,
      lastAppliedRequestId: 4,
    },
  });
  useVectorStore.setState({
    sourceId: "img-1",
    document: null,
    documentDesignSignature: null,
    stale: false,
    canUndo: false,
    canRedo: false,
    rasterRevision: null,
    inputInfo: null,
    isLoadingInput: false,
    isVectorizing: false,
    error: null,
    nextRequestId: 0,
    activeRequestId: 0,
    selectedComponentId: null,
    selectedNodeId: null,
    editMode: false,
    alphaThreshold: 128,
  });
}

describe("estado de vectorización", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    releaseMock.mockResolvedValue(undefined);
    resetStores();
  });

  it("vectoriza con los parámetros físicos del bastidor y el diseño", async () => {
    vectorizeMock.mockResolvedValue({
      ...envelope(),
      requestId: 1,
      applied: true,
    } satisfies VectorizeResult);

    await useVectorStore.getState().vectorize();

    expect(vectorizeMock).toHaveBeenCalledWith(
      "img-1",
      {
        alphaThreshold: 128,
        hoopId: "hoop-100x100",
        hoopWidthMm: 100,
        hoopHeightMm: 100,
        designWidthMm: 100,
        designHeightMm: 50,
      },
      1,
    );
    const state = useVectorStore.getState();
    expect(state.document?.id).toBe("doc-img-fixture-r4");
    expect(state.documentDesignSignature).toBe(PROJECT_SIGNATURE);
    expect(state.stale).toBe(false);
    expect(state.rasterRevision).toBe(4);
    expect(state.isVectorizing).toBe(false);
    expect(state.selectedComponentId).toBeNull();
    expect(state.editMode).toBe(false);
    expect(state.error).toBeNull();
  });

  it("no vectoriza sin bastidor y diseño seleccionados", async () => {
    useProjectStore.setState({ selectedHoopId: null, designSize: null });
    await useVectorStore.getState().vectorize();
    expect(vectorizeMock).not.toHaveBeenCalled();
    expect(useVectorStore.getState().error?.code).toBe(
      "vectorization_unavailable",
    );
  });

  it("descarta respuestas obsoletas de peticiones anteriores", async () => {
    let resolveFirst!: (value: VectorizeResult) => void;
    let resolveSecond!: (value: VectorizeResult) => void;
    vectorizeMock
      .mockImplementationOnce(
        () => new Promise<VectorizeResult>((resolve) => (resolveFirst = resolve)),
      )
      .mockImplementationOnce(
        () => new Promise<VectorizeResult>((resolve) => (resolveSecond = resolve)),
      );

    const first = useVectorStore.getState().vectorize();
    expect(useVectorStore.getState().isVectorizing).toBe(true);
    const second = useVectorStore.getState().vectorize();

    resolveSecond({
      ...envelope({ document: documentCopy(2) }),
      requestId: 2,
      applied: true,
    });
    await second;
    expect(useVectorStore.getState().document?.revision).toBe(2);
    expect(useVectorStore.getState().isVectorizing).toBe(false);

    resolveFirst({
      ...envelope({ document: documentCopy(0) }),
      requestId: 1,
      applied: true,
    });
    await first;
    expect(useVectorStore.getState().document?.revision).toBe(2);
  });

  it("ignora errores obsoletos sin ocultar la solicitud vigente", async () => {
    let rejectFirst!: (error: Error) => void;
    let resolveSecond!: (value: VectorizeResult) => void;
    vectorizeMock
      .mockImplementationOnce(
        () => new Promise<VectorizeResult>((_, reject) => (rejectFirst = reject)),
      )
      .mockImplementationOnce(
        () => new Promise<VectorizeResult>((resolve) => (resolveSecond = resolve)),
      );

    const first = useVectorStore.getState().vectorize();
    const second = useVectorStore.getState().vectorize();

    rejectFirst(new Error("Fallo obsoleto"));
    await first;
    expect(useVectorStore.getState().isVectorizing).toBe(true);
    expect(useVectorStore.getState().error).toBeNull();

    resolveSecond({ ...envelope(), requestId: 2, applied: true });
    await second;
    expect(useVectorStore.getState().isVectorizing).toBe(false);
    expect(useVectorStore.getState().document).not.toBeNull();
  });

  it("expone errores de vectorización comprensibles", async () => {
    vectorizeMock.mockRejectedValue(
      new Error("La reducción de colores debe estar activa."),
    );
    await useVectorStore.getState().vectorize();
    expect(useVectorStore.getState().error?.message).toBe(
      "La reducción de colores debe estar activa.",
    );
    expect(useVectorStore.getState().isVectorizing).toBe(false);
    expect(useVectorStore.getState().document).toBeNull();
  });

  it("consulta la entrada y expone bloqueos sin procesar", async () => {
    inspectMock.mockResolvedValue(
      inputInfo({
        ready: false,
        blockers: ["Procesa la imagen antes de vectorizar."],
        rasterWidth: 0,
        rasterHeight: 0,
        paletteColorCount: 0,
      }),
    );
    await useVectorStore.getState().refreshInput();
    expect(useVectorStore.getState().inputInfo?.ready).toBe(false);
    expect(useVectorStore.getState().inputInfo?.blockers[0]).toContain(
      "Procesa la imagen",
    );
    expect(useVectorStore.getState().isLoadingInput).toBe(false);
  });

  it("recupera el documento vigente y su obsolescencia desde Rust", async () => {
    getMock.mockResolvedValue(envelope({ stale: true, canUndo: true }));
    await useVectorStore.getState().refreshDocument();
    const state = useVectorStore.getState();
    expect(state.document?.id).toBe("doc-img-fixture-r4");
    expect(state.stale).toBe(true);
    expect(state.canUndo).toBe(true);
    expect(state.documentDesignSignature).toBe(PROJECT_SIGNATURE);
  });

  it("bloquea ediciones cuando el documento está obsoleto o cambió el diseño", async () => {
    useVectorStore.setState({
      document: documentCopy(),
      documentDesignSignature: PROJECT_SIGNATURE,
      stale: true,
    });
    const staleResult = await useVectorStore
      .getState()
      .applyEdit({ type: "deleteComponent", componentId: "comp-0-0" });
    expect(staleResult).toBe(false);
    expect(applyMock).not.toHaveBeenCalled();
    expect(useVectorStore.getState().error?.code).toBe("vector_stale");

    useVectorStore.setState({ stale: false, error: null });
    useProjectStore.setState({ designSize: { widthMm: 60, heightMm: 30 } });
    const changedDesign = await useVectorStore
      .getState()
      .applyEdit({ type: "deleteComponent", componentId: "comp-0-0" });
    expect(changedDesign).toBe(false);
    expect(applyMock).not.toHaveBeenCalled();
    expect(useVectorStore.getState().error?.message).toContain(
      "bastidor o el tamaño del diseño",
    );
  });

  it("aplica ediciones confirmadas por Rust y actualiza el historial", async () => {
    const edited = documentCopy(1);
    edited.components = edited.components.filter(
      (component) => component.id !== "comp-0-0",
    );
    useVectorStore.setState({
      document: documentCopy(),
      documentDesignSignature: PROJECT_SIGNATURE,
      selectedComponentId: "comp-0-0",
      selectedNodeId: "n0",
      editMode: true,
    });
    applyMock.mockResolvedValue({
      ...envelope({ document: edited, canUndo: true }),
      changed: true,
    });

    const operation = {
      type: "deleteComponent" as const,
      componentId: "comp-0-0",
    };
    const changed = await useVectorStore.getState().applyEdit(operation);

    expect(changed).toBe(true);
    expect(applyMock).toHaveBeenCalledWith("img-1", operation);
    const state = useVectorStore.getState();
    expect(state.document?.revision).toBe(1);
    expect(state.document?.components).toHaveLength(2);
    expect(state.canUndo).toBe(true);
    expect(state.selectedComponentId).toBeNull();
    expect(state.selectedNodeId).toBeNull();
    expect(state.editMode).toBe(true);
    expect(state.error).toBeNull();
  });

  it("marca el documento como obsoleto si Rust rechaza la edición por revisión", async () => {
    useVectorStore.setState({
      document: documentCopy(),
      documentDesignSignature: PROJECT_SIGNATURE,
    });
    applyMock.mockRejectedValue(
      new VectorServiceError({
        code: "vector_stale",
        message: "El resultado raster cambió desde la vectorización.",
      }),
    );
    const changed = await useVectorStore.getState().applyEdit({
      type: "deleteComponent",
      componentId: "comp-0-0",
    });
    expect(changed).toBe(false);
    expect(useVectorStore.getState().stale).toBe(true);
    expect(useVectorStore.getState().error?.message).toContain("resultado raster cambió");
  });

  it("deshacer y rehacer delegan en Rust y conservan selección válida", async () => {
    useVectorStore.setState({
      document: documentCopy(2),
      documentDesignSignature: PROJECT_SIGNATURE,
      selectedComponentId: "comp-0-0",
      canUndo: true,
    });
    undoMock.mockResolvedValue({
      ...envelope({ document: documentCopy(3), canRedo: true, canUndo: false }),
      changed: true,
    });
    await useVectorStore.getState().undo();
    expect(undoMock).toHaveBeenCalledWith("img-1");
    expect(useVectorStore.getState().document?.revision).toBe(3);
    expect(useVectorStore.getState().canRedo).toBe(true);
    expect(useVectorStore.getState().selectedComponentId).toBe("comp-0-0");

    redoMock.mockResolvedValue({
      ...envelope({ document: documentCopy(4), canUndo: true }),
      changed: true,
    });
    await useVectorStore.getState().redo();
    expect(redoMock).toHaveBeenCalledWith("img-1");
    expect(useVectorStore.getState().document?.revision).toBe(4);
    expect(useVectorStore.getState().canUndo).toBe(true);
  });

  it("selecciona componentes, nodos y activa el modo de edición", () => {
    const store = useVectorStore.getState();
    useVectorStore.setState({ document: documentCopy() });
    store.selectComponent("comp-0-0");
    store.selectNode("n1");
    store.setEditMode(true);
    expect(useVectorStore.getState().selectedComponentId).toBe("comp-0-0");
    expect(useVectorStore.getState().selectedNodeId).toBe("n1");
    expect(useVectorStore.getState().editMode).toBe(true);

    // Cambiar de componente limpia la selección de nodo.
    useVectorStore.getState().selectComponent("comp-1-0");
    expect(useVectorStore.getState().selectedNodeId).toBeNull();
  });

  it("al cambiar de origen libera el documento anterior y limpia el estado", () => {
    useVectorStore.setState({
      document: documentCopy(),
      documentDesignSignature: PROJECT_SIGNATURE,
      stale: true,
      error: { code: "x", message: "error previo" },
    });
    useVectorStore.getState().syncSource("img-2");
    expect(releaseMock).toHaveBeenCalledWith("img-1");
    const state = useVectorStore.getState();
    expect(state.sourceId).toBe("img-2");
    expect(state.document).toBeNull();
    expect(state.stale).toBe(false);
    expect(state.error).toBeNull();
  });
});

