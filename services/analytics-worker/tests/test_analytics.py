import pytest
from datetime import datetime
from pydantic import BaseModel

class NormalizationTestModel(BaseModel):
    id: str
    value: float
    timestamp: datetime

def test_normalization():
    data = {
        "id": "test-1",
        "value": 42.5,
        "timestamp": "2026-07-03T18:00:00Z"
    }
    model = NormalizationTestModel(**data)
    assert model.id == "test-1"
    assert model.value == 42.5
    assert model.timestamp.year == 2026
