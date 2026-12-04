export interface Resource<Value> {
  value: Value | null;
  isLoading: boolean;
  reload: () => void;
}
